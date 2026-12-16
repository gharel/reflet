//! Mes photos ailleurs (spec 016) : empreinte visuelle calculée sur l'ordinateur, comparée aux images
//! des pages déjà trouvées. Des images sont comparées, jamais des visages, et aucune ne part d'ici.

use std::collections::HashSet;
use std::io::Cursor;

use base64::Engine;
use futures::StreamExt;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};
use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::comptes::Compte;
use crate::reseau::{Autorisation, Client, SOURCE_COMPTES, SOURCE_PAGE};
use crate::suivi::Suivi;
use crate::veille::{Page, cle_page, hote_public};
use crate::{Erreur, maintenant};

pub const MAX_PHOTOS: usize = 20;
const MAX_PAGES: usize = 80;
const IMAGES_PAR_PAGE: usize = 15;
const MAX_IMAGES: usize = 500;
const OCTETS_MAX: usize = 25 * 1024 * 1024;
/// Côté de la grille : 16 × 16 comparaisons, soit 256 bits.
const COTE: u32 = 16;
/// Écart toléré, en bits : une copie réduite ou recompressée en change une poignée.
const ECART: u32 = 22;

/// Photo suivie : son empreinte, jamais l'image.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Photo {
    pub id: String,
    /// « GitHub, marie_ex » ou « Photo choisie le 16 décembre ».
    pub nom: String,
    /// Adresse publique de l'image d'un compte ; vide pour un fichier choisi.
    pub image: String,
    /// Profil du compte ; vide pour un fichier choisi.
    pub compte: String,
    pub empreinte: String,
    pub ajoutee_le: String,
}

/// Image d'une page qui reprend une photo suivie.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Copie {
    pub photo: String,
    pub page: String,
    pub hote: String,
    pub titre: String,
    pub image: String,
    pub vu_le: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Album {
    pub photos: Vec<Photo>,
    pub copies: Vec<Copie>,
    pub le: String,
    /// Images comparées et pages relues la dernière fois.
    pub images: usize,
    pub pages: usize,
}

/// Ce que contient un fichier choisi, avant toute publication.
#[derive(Debug, Clone, Serialize, PartialEq, Default)]
pub struct Examen {
    pub empreinte: String,
    pub largeur: u32,
    pub hauteur: u32,
    /// Données cachées : libellé, valeur.
    pub cachees: Vec<(String, String)>,
    /// La position figure dans le fichier.
    pub position: bool,
}

fn ouvrir(octets: &[u8]) -> Result<(DynamicImage, ImageFormat), Erreur> {
    let illisible = |_| Erreur::Entree("image illisible : choisissez un JPEG, un PNG, un WebP ou un GIF".into());
    let mut lecteur = ImageReader::new(Cursor::new(octets)).with_guessed_format().map_err(|e| illisible(e.into()))?;
    let mut limites = image::Limits::default();
    limites.max_image_width = Some(16_000);
    limites.max_image_height = Some(16_000);
    limites.max_alloc = Some(400 * 1024 * 1024);
    lecteur.limits(limites);
    let format = lecteur.format().unwrap_or(ImageFormat::Png);
    let mut decodeur = lecteur.into_decoder().map_err(illisible)?;
    let sens = decodeur.orientation().map_err(illisible)?;
    let mut image = DynamicImage::from_decoder(decodeur).map_err(illisible)?;
    image.apply_orientation(sens);
    Ok((image, format))
}

/// 256 bits : chaque case est-elle plus claire que sa voisine de droite ? `None` pour une image unie
/// ou trop petite, qui ressemblerait à toutes les autres.
fn empreinte_de(image: &DynamicImage) -> Option<String> {
    if image.width() < 40 || image.height() < 40 {
        return None;
    }
    // Fond transparent : comparé sur du blanc, comme un navigateur l'affiche.
    let mut fond = image::RgbaImage::from_pixel(image.width(), image.height(), image::Rgba([255, 255, 255, 255]));
    image::imageops::overlay(&mut fond, &image.to_rgba8(), 0, 0);
    let gris =
        DynamicImage::ImageRgba8(fond).resize_exact(COTE + 1, COTE, image::imageops::FilterType::Triangle).to_luma8();
    let mut bits = [0u8; (COTE * COTE / 8) as usize];
    let mut contraste = 0u32;
    for y in 0..COTE {
        for x in 0..COTE {
            let (a, b) = (gris.get_pixel(x, y)[0], gris.get_pixel(x + 1, y)[0]);
            contraste += u32::from(a.abs_diff(b) >= 4);
            if a > b {
                let i = y * COTE + x;
                if let Some(o) = bits.get_mut((i / 8) as usize) {
                    *o |= 1 << (i % 8);
                }
            }
        }
    }
    // Aplat, logo très simple : trop peu de relief pour prouver quoi que ce soit.
    (contraste >= COTE * COTE / 4).then(|| hex::encode(bits))
}

/// Deux empreintes de la même image, à une réduction ou une recompression près.
pub fn pareilles(a: &str, b: &str) -> bool {
    let (Ok(a), Ok(b)) = (hex::decode(a), hex::decode(b)) else { return false };
    !a.is_empty() && a.len() == b.len() && a.iter().zip(&b).map(|(x, y)| (x ^ y).count_ones()).sum::<u32>() <= ECART
}

fn depuis_base64(donnees: &str) -> Result<Vec<u8>, Erreur> {
    if donnees.len() > OCTETS_MAX / 3 * 4 + 4 {
        return Err(Erreur::Refus("image trop lourde : 25 Mo au plus".into()));
    }
    base64::engine::general_purpose::STANDARD.decode(donnees).map_err(|_| Erreur::Entree("image illisible".into()))
}

fn donnees_cachees(octets: &[u8]) -> (Vec<(String, String)>, bool) {
    use exif::Tag;
    const LIBELLES: &[(Tag, &str)] = &[
        (Tag::GPSLatitude, "Latitude"),
        (Tag::GPSLongitude, "Longitude"),
        (Tag::DateTimeOriginal, "Date de prise de vue"),
        (Tag::Make, "Marque de l’appareil"),
        (Tag::Model, "Modèle de l’appareil"),
        (Tag::BodySerialNumber, "Numéro de série de l’appareil"),
        (Tag::CameraOwnerName, "Propriétaire de l’appareil"),
        (Tag::Artist, "Auteur"),
        (Tag::Copyright, "Droits"),
        (Tag::Software, "Logiciel"),
        (Tag::ImageDescription, "Description"),
    ];
    let mut v: Vec<(String, String)> = Vec::new();
    let mut position = false;
    if let Ok(e) = exif::Reader::new().read_from_container(&mut Cursor::new(octets)) {
        for (tag, libelle) in LIBELLES {
            let Some(f) = e.get_field(*tag, exif::In::PRIMARY) else { continue };
            let t = f.display_value().with_unit(&e).to_string();
            let t = t.trim_matches(|c: char| c == '"' || c.is_whitespace()).to_string();
            let t = if libelle.ends_with("itude") {
                t.replace(" deg ", "° ").replace(" min ", "′ ").replace(" sec ", "″ ")
            } else {
                t
            };
            if t.is_empty() {
                continue;
            }
            position |= *tag == Tag::GPSLatitude;
            v.push(((*libelle).into(), t.chars().take(120).collect()));
        }
    }
    let contient = |m: &[u8]| octets.windows(m.len()).any(|w| w == m);
    if contient(b"http://ns.adobe.com/xap/1.0/") || contient(b"XML:com.adobe.xmp") {
        v.push(("Fiche XMP".into(), "historique ou légende ajoutés par un logiciel".into()));
    }
    if contient(b"Photoshop 3.0\0") {
        v.push(("Fiche IPTC".into(), "légende, auteur ou lieu ajoutés par un logiciel".into()));
    }
    (v, position)
}

/// Lit un fichier choisi : empreinte et données cachées. Rien n'est gardé.
pub fn examiner(donnees: &str) -> Result<Examen, Erreur> {
    let octets = depuis_base64(donnees)?;
    let (image, _) = ouvrir(&octets)?;
    let (cachees, position) = donnees_cachees(&octets);
    Ok(Examen {
        empreinte: empreinte_de(&image).unwrap_or_default(),
        largeur: image.width(),
        hauteur: image.height(),
        cachees,
        position,
    })
}

/// Copie sans aucune donnée cachée : l'image est redessinée, dans le bon sens. Rend aussi l'extension.
pub fn nettoyer(donnees: &str) -> Result<(Vec<u8>, &'static str), Erreur> {
    let (image, format) = ouvrir(&depuis_base64(donnees)?)?;
    let mut v = Vec::new();
    let rate = |e: image::ImageError| Erreur::Donnees(e.to_string());
    if format == ImageFormat::Jpeg {
        let code = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut v, 93);
        image.to_rgb8().write_with_encoder(code).map_err(rate)?;
        return Ok((v, "jpg"));
    }
    image.write_to(&mut Cursor::new(&mut v), ImageFormat::Png).map_err(rate)?;
    Ok((v, "png"))
}

/// Suit un fichier choisi par son empreinte.
pub fn suivre(album: &mut Album, empreinte: &str) -> Result<(), Erreur> {
    if hex::decode(empreinte).map_or(0, |o| o.len()) != (COTE * COTE / 8) as usize {
        return Err(Erreur::Refus("image trop simple ou trop petite pour être reconnue ailleurs".into()));
    }
    if album.photos.iter().any(|p| p.empreinte == empreinte) {
        return Err(Erreur::Refus("cette photo est déjà suivie".into()));
    }
    if album.photos.len() >= MAX_PHOTOS {
        return Err(Erreur::Refus(format!("{MAX_PHOTOS} photos au plus")));
    }
    album.photos.push(Photo {
        id: empreinte.chars().take(16).collect(),
        nom: "Photo choisie".into(),
        empreinte: empreinte.into(),
        ajoutee_le: maintenant(),
        ..Default::default()
    });
    Ok(())
}

pub fn retirer(album: &mut Album, id: &str) {
    album.photos.retain(|p| p.id != id);
    album.copies.retain(|c| c.photo != id);
}

/// Images d'une page : celle de présentation d'abord, puis celles du contenu.
fn images_de(html: &str, adresse: &str) -> Vec<String> {
    let Ok(base) = url::Url::parse(adresse) else { return Vec::new() };
    let mut v: Vec<String> = Vec::new();
    let mut noter = |brut: &str| {
        let Ok(u) = base.join(&brut.trim().replace("&amp;", "&")) else { return };
        let a = u.to_string();
        let chemin = u.path().to_ascii_lowercase();
        if v.len() < IMAGES_PAR_PAGE && !chemin.ends_with(".svg") && hote_public(&a).is_some() && !v.contains(&a) {
            v.push(a);
        }
    };
    for motif in [
        r#"(?is)<meta[^>]+(?:property|name)\s*=\s*["'](?:og:image|twitter:image)["'][^>]+content\s*=\s*["']([^"']+)["']"#,
        r#"(?is)<meta[^>]+content\s*=\s*["']([^"']+)["'][^>]+(?:property|name)\s*=\s*["'](?:og:image|twitter:image)["']"#,
        r#"(?is)<img\b[^>]*?\s(?:data-src|src)\s*=\s*["']([^"']+)["']"#,
    ] {
        let Ok(re) = Regex::new(motif) else { continue };
        for c in re.captures_iter(html) {
            noter(&c[1]);
        }
    }
    v
}

async fn lire_image(client: &Client, source: &str, adresse: &str) -> Option<String> {
    let hote = hote_public(adresse)?;
    let r = client.get(source, adresse, &[("accept", "image/*")], &Autorisation::avec([hote])).await.ok()?;
    let octets = r.image.filter(|_| r.statut == 200)?;
    tokio::task::spawn_blocking(move || ouvrir(&octets).ok().and_then(|(i, _)| empreinte_de(&i))).await.ok()?
}

/// Photos publiques des comptes du profil. Une photo déjà suivie n'est pas relue.
async fn des_comptes(client: &Client, comptes: &[Compte], connues: &[Photo]) -> Vec<Photo> {
    let mut v: Vec<Photo> = Vec::new();
    for c in comptes.iter().filter(|c| !c.photo.is_empty()) {
        if let Some(p) = connues.iter().find(|p| p.image == c.photo) {
            v.push(p.clone());
            continue;
        }
        let Some(empreinte) = lire_image(client, SOURCE_COMPTES, &c.photo).await else { continue };
        v.push(Photo {
            id: empreinte.chars().take(16).collect(),
            nom: format!("{}, {}", c.service, c.identifiant),
            image: c.photo.clone(),
            compte: c.adresse.clone(),
            empreinte,
            ajoutee_le: maintenant(),
        });
    }
    v
}

/// Réunit les photos des comptes, relit les pages trouvées et compare leurs images. Sur arrêt, rend
/// l'album d'avant.
pub async fn comparer(client: &Client, avant: &Album, comptes: &[Compte], pages: &[Page], suivi: &Suivi) -> Album {
    let mut album = avant.clone();
    suivi.avancer("photos", 0, 0, None);
    let reunir = des_comptes(client, comptes, &avant.photos);
    let nouvelles = tokio::select! {
        biased;
        () = suivi.arret.attendre() => return album,
        v = reunir => v,
    };
    album.photos.retain(|p| p.compte.is_empty());
    for p in nouvelles {
        // Le même portrait sur deux comptes n'est suivi qu'une fois.
        if album.photos.len() < MAX_PHOTOS && !album.photos.iter().any(|x| pareilles(&x.empreinte, &p.empreinte)) {
            album.photos.push(p);
        }
    }
    album.le = maintenant();
    (album.copies, album.images, album.pages) = (Vec::new(), 0, 0);
    if album.photos.is_empty() {
        return album;
    }
    // Les pages de vos propres comptes montrent forcément votre photo.
    let miens: HashSet<String> = comptes.iter().map(|c| cle_page(&c.adresse)).collect();
    let a_lire: Vec<Page> = pages
        .iter()
        .filter(|p| p.lue && !p.pdf && !miens.contains(&cle_page(&p.adresse)))
        .take(MAX_PAGES)
        .cloned()
        .collect();
    let total = a_lire.len();
    let mut flux = futures::stream::iter(a_lire)
        .map(|p| async move {
            let nu = p.hote.strip_prefix("www.").unwrap_or(&p.hote).to_string();
            let permis = Autorisation::avec([p.hote.clone(), format!("www.{nu}"), nu]);
            let r = client.get(SOURCE_PAGE, &p.adresse, &[("accept", "text/html")], &permis).await.ok();
            let images =
                r.filter(|r| r.statut == 200).map(|r| images_de(&r.corps, &r.adresse_finale)).unwrap_or_default();
            let lues = futures::future::join_all(images.into_iter().map(|a| async move {
                let e = lire_image(client, SOURCE_PAGE, &a).await;
                (a, e)
            }));
            (p, lues.await)
        })
        .buffer_unordered(3);
    let mut fait = 0;
    loop {
        let suivant = tokio::select! {
            biased;
            () = suivi.arret.attendre() => return avant.clone(),
            x = flux.next() => x,
        };
        let Some((p, images)) = suivant else { break };
        fait += 1;
        album.pages += 1;
        for (adresse, empreinte) in images {
            let Some(e) = empreinte else { continue };
            album.images += 1;
            let photo = album.photos.iter().find(|x| pareilles(&x.empreinte, &e)).map(|x| x.id.clone());
            if let Some(photo) = photo
                && !album.copies.iter().any(|c| c.photo == photo && c.page == p.adresse)
            {
                album.copies.push(Copie {
                    photo,
                    page: p.adresse.clone(),
                    hote: p.hote.clone(),
                    titre: p.titre.clone(),
                    image: adresse,
                    vu_le: album.le.clone(),
                });
            }
        }
        suivi.avancer("photos", fait, total, None);
        if album.images >= MAX_IMAGES {
            break;
        }
    }
    album
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb, RgbImage};

    /// Scène fictive : des taches de lumière placées selon la graine.
    fn scene(l: u32, h: u32, graine: f32) -> DynamicImage {
        DynamicImage::ImageRgb8(RgbImage::from_fn(l, h, |x, y| {
            let (u, v) = (x as f32 / l as f32, y as f32 / h as f32);
            let t = (u * 17.0 + graine).sin() * (v * 13.0 + graine * 2.0).cos() + (u * v * 23.0 * graine).sin();
            let g = ((t + 2.0) * 60.0) as u8;
            Rgb([g, g.saturating_add(10), g / 2])
        }))
    }

    fn jpeg(i: &DynamicImage, qualite: u8) -> Vec<u8> {
        let mut v = Vec::new();
        i.write_with_encoder(image::codecs::jpeg::JpegEncoder::new_with_quality(&mut v, qualite)).unwrap();
        v
    }

    #[test]
    fn copie_reduite_reconnue_autre_photo_non() {
        let grande = scene(900, 600, 1.3);
        let e = empreinte_de(&grande).unwrap();
        let petite =
            ouvrir(&jpeg(&grande.resize_exact(150, 100, image::imageops::FilterType::Lanczos3), 55)).unwrap().0;
        assert!(pareilles(&e, &empreinte_de(&petite).unwrap()));
        for g in [1.5, 2.1, 3.7, 5.2] {
            assert!(!pareilles(&e, &empreinte_de(&scene(900, 600, g)).unwrap()), "{g}");
        }
        // Un aplat ressemblerait à n'importe quel autre.
        assert_eq!(empreinte_de(&DynamicImage::new_rgb8(300, 300)), None);
    }

    /// JPEG avec une étiquette EXIF : position et sens de lecture.
    fn avec_exif() -> Vec<u8> {
        let mut tiff: Vec<u8> = b"II\x2a\0\x08\0\0\0".to_vec();
        let mut ifd = |entrees: &[(u16, u16, u32, u32)]| {
            tiff.extend(u16::try_from(entrees.len()).unwrap().to_le_bytes());
            for (tag, genre, n, v) in entrees {
                tiff.extend(tag.to_le_bytes());
                tiff.extend(genre.to_le_bytes());
                tiff.extend(n.to_le_bytes());
                tiff.extend(v.to_le_bytes());
            }
            tiff.extend(0u32.to_le_bytes());
        };
        // Marque, sens (6 : quart de tour), puis renvoi vers la position.
        ifd(&[(0x010f, 2, 4, u32::from_le_bytes(*b"Abc\0")), (0x0112, 3, 1, 6), (0x8825, 4, 1, 50)]);
        ifd(&[(1, 2, 2, u32::from_le_bytes(*b"S\0\0\0")), (2, 5, 3, 80)]);
        for x in [22u32, 1, 16, 1, 30, 1] {
            tiff.extend(x.to_le_bytes());
        }
        let j = jpeg(&scene(120, 80, 1.0), 90);
        let mut v = j[..2].to_vec();
        v.extend([0xff, 0xe1]);
        v.extend(u16::try_from(tiff.len() + 8).unwrap().to_be_bytes());
        v.extend(b"Exif\0\0");
        v.extend(tiff);
        v.extend(&j[2..]);
        v
    }

    #[test]
    fn donnees_cachees_montrees_puis_retirees() {
        let b64 = |o: &[u8]| base64::engine::general_purpose::STANDARD.encode(o);
        let e = examiner(&b64(&avec_exif())).unwrap();
        assert!(e.position);
        assert!(e.cachees.contains(&("Marque de l’appareil".into(), "Abc".into())));
        assert!(e.cachees.contains(&("Latitude".into(), "22° 16′ 30″ S".into())), "{:?}", e.cachees);
        // Le quart de tour est appliqué.
        assert_eq!((e.largeur, e.hauteur), (80, 120));
        let (propre, ext) = nettoyer(&b64(&avec_exif())).unwrap();
        assert_eq!(ext, "jpg");
        let e2 = examiner(&b64(&propre)).unwrap();
        assert!(e2.cachees.is_empty() && !e2.position);
        assert_eq!((e2.largeur, e2.hauteur), (80, 120));
        assert!(examiner("pas une image").is_err());
    }

    #[test]
    fn images_d_une_page() {
        let h = r#"<meta property="og:image" content="/p.jpg?a=1&amp;b=2"><img class="x" src="logo.svg"><img src="a/b.png"><img src="data:image/png;base64,AA"><img src="http://192.168.0.1/x.png">"#;
        assert_eq!(
            images_de(h, "https://x.example/d/"),
            ["https://x.example/p.jpg?a=1&b=2", "https://x.example/d/a/b.png"]
        );
    }

    #[test]
    fn suivre_et_retirer() {
        let mut a = Album::default();
        let e = empreinte_de(&scene(300, 300, 2.0)).unwrap();
        suivre(&mut a, &e).unwrap();
        assert!(suivre(&mut a, &e).is_err());
        assert!(suivre(&mut a, "").is_err());
        let id = a.photos[0].id.clone();
        a.copies.push(Copie { photo: id.clone(), ..Default::default() });
        retirer(&mut a, &id);
        assert!(a.photos.is_empty() && a.copies.is_empty());
    }
}
