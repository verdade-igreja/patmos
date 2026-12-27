//! Dev tool: the sample library of the volunteer test (docs/design/15-ux/tickets/38).
//! `scripts/volunteer-test-library.sh <folder>` makes the pictures and videos and calls it.
//!
//! `cargo run -p patmos-library --example volunteer_test -- <data dir> <folder with the files>`
//!
//! The words of the songs were written for this test. No song of a church is in it.

use std::path::Path;

use patmos_core::Song;
use patmos_library::{Library, LibraryError, MediaId};

/// The songs of the run order come first. "Rio de alegria" is not in it: task 5 looks for it.
const SONGS: [(&str, &str); 10] = [
    (
        "Luz da manhã",
        "[Verso 1]\nA noite vai passando\nE o dia vem chegar\nA luz que nos desperta\nNos chama a caminhar\n\n[Refrão]\nLuz da manhã, vem brilhar\nSobre a casa e sobre o mar\nLuz da manhã, vem mostrar\nO caminho de voltar\n\n[Verso 2]\nA porta está aberta\nA mesa posta está\nQuem chega cansado\nAqui descansará\n\n[Refrão]\n\n[Ponte]\nE cada dia é novo\nE novo é o cantar\n\n[Refrão]",
    ),
    (
        "Mesa posta",
        // "canssado" is wrong on purpose: task 6 fixes it on air.
        "[Verso 1]\nVem, senta com a gente\nHá pão para partir\nQuem veio de tão longe\nNão precisa mais partir\n\n[Refrão]\nHá lugar, há lugar\nPara o povo canssado\nHá lugar, há lugar\nVem sentar ao nosso lado\n\n[Verso 2]\nTraz a tua história\nTraz o teu pesar\nA mesa que é de todos\nTem sempre um lugar\n\n[Refrão]",
    ),
    (
        "Firme como o monte",
        "[Verso 1]\nVem o vento, vem a chuva\nO monte não se vai\nO que foi bem firmado\nNo temporal não cai\n\n[Refrão]\nFirme como o monte\nEu quero caminhar\nFirme como o monte\nSem nada a me abalar\n\n[Verso 2]\nVem a noite, vem a sede\nA fonte não secou\nQuem bebe dessa água\nJamais se perdeu\n\n[Refrão]",
    ),
    (
        "Rio de alegria",
        "[Verso 1]\nCorre um rio na cidade\nCorre manso, corre bem\nOnde passa, a terra seca\nVira campo outra vez\n\n[Refrão]\nRio de alegria\nCorre em nosso chão\nLava toda a tristeza\nEnche o coração",
    ),
    (
        "Canto da colheita",
        "[Verso 1]\nQuem semeia com cuidado\nVai colher com o seu cantar\n\n[Refrão]\nÉ tempo de colheita\nÉ tempo de cantar",
    ),
    (
        "Casa aberta",
        "[Verso 1]\nA casa está aberta\nA luz ficou acesa\n\n[Refrão]\nEntra e fica\nA casa é tua também",
    ),
    (
        "Estrela do caminho",
        "[Verso 1]\nNa estrada tão comprida\nUma estrela a me guiar\n\n[Refrão]\nEstrela do caminho\nMe ensina a caminhar",
    ),
    (
        "Mãos dadas",
        "[Verso 1]\nNinguém caminha sozinho\nNinguém fica para trás\n\n[Refrão]\nDe mãos dadas vamos\nEm busca da paz",
    ),
    (
        "Rio que não seca",
        "[Verso 1]\nTem um rio que não seca\nNo tempo do verão\n\n[Refrão]\nVem beber, vem beber\nDessa água do chão",
    ),
    (
        "Tempo de voltar",
        "[Verso 1]\nLonge andei, longe fiquei\nMas é tempo de voltar\n\n[Refrão]\nEu vou voltar, eu vou voltar\nPara casa, para o lar",
    ),
];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [dir, files] = &args[..] else {
        eprintln!("usage: volunteer_test <data dir> <folder with the files>");
        std::process::exit(2);
    };
    if let Err(err) = fill(Path::new(dir), Path::new(files)) {
        eprintln!("the sample library was not made: {err}");
        std::process::exit(1);
    }
}

fn fill(dir: &Path, files: &Path) -> Result<(), LibraryError> {
    let mut library = Library::open(&dir.join("patmos.db"))?;
    let mut songs = Vec::new();
    for (title, text) in SONGS {
        songs.push(library.add_song(&Song::from_pasted(title, text))?);
    }
    let fundos = library
        .playlists()?
        .into_iter()
        .find(|playlist| playlist.builtin)
        .map(|playlist| playlist.id);
    let mut backgrounds: Vec<MediaId> = Vec::new();
    for name in [
        "Azul.jpg",
        "Dourado.jpg",
        "Verde.jpg",
        "Vinho.jpg",
        "Luzes.mp4",
        "Ondas.mp4",
    ] {
        let id = library.import_media(&files.join(name))?;
        if let Some(fundos) = fundos {
            library.add_to_playlist(fundos, id)?;
        }
        backgrounds.push(id);
    }
    let video = library.import_media(&files.join("Vídeo da missão.mp4"))?;
    let notices = [
        library.import_media(&files.join("Aviso 1.png"))?,
        library.import_media(&files.join("Aviso 2.png"))?,
    ];
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let event = library.create_event(&today, "Culto de teste")?;
    library.set_event_background(event, backgrounds.first().copied())?;
    library.add_section(event, "Louvor", None)?;
    for song in &songs[..3] {
        library.add_item(event, *song)?;
    }
    library.add_section(event, "Mensagem", None)?;
    library.add_video_item(event, video)?;
    library.add_deck_item(event, "Avisos", &notices)?;
    println!(
        "{} songs, {} files, one run order",
        songs.len(),
        backgrounds.len() + 3
    );
    Ok(())
}
