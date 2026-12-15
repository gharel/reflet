//! Essai à la main des vraies sources : `cargo run -p reflet-core --example essai_reseau -- opt.nc`.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use reflet_core::reseau::{Client, Journal};
use reflet_core::{domaine, entreprise, numeros, site, variantes};

#[tokio::main]
async fn main() {
    let cible = std::env::args().nth(1).unwrap_or_else(|| "opt.nc".into());
    let c = Client::nouveau(Journal::default()).unwrap();
    match numeros::reconnaitre(&cible) {
        numeros::Requete::Domaine(d) => {
            println!("ENREGISTREMENT {:#?}", domaine::enregistrement(&c, &d).await);
            println!("DNS {:#?}", domaine::dns(&c, &d).await);
            let cert = domaine::certificats(&c, &d).await;
            println!("CERTS {:?}", cert.map(|x| (x.nombre, x.premier_vu, x.sous_domaines.len(), x.constats)));
            println!("SITE {:#?}", site::analyser(&c, &d).await);
            println!(
                "VARIANTES {:?}",
                variantes::existantes(&c, &d).await.map(|v| v.into_iter().map(|x| x.domaine).collect::<Vec<_>>())
            );
        }
        numeros::Requete::Nom(n) => println!("{:#?}", entreprise::chercher(&c, &n).await),
        r => println!("{:#?}", entreprise::fiche(&c, &r).await),
    }
    for e in c.journal.entrees() {
        println!("{} {} {} {}", e.source, e.adresse, e.resultat, e.duree_ms);
    }
}
