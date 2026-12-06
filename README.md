# Nova e il Laboratorio delle Equazioni

Gioco matematico grafico in **Rust**, rivolto in particolare a studentesse e studenti di **terza media**. È un'avventura a enigmi: Nova esplora un laboratorio spento insieme al piccolo robot Bit e deve riattivare i macchinari risolvendo equazioni di primo grado.

La grafica 2D usa [Macroquad](https://macroquad.rs/). Personaggi, ambienti e animazioni sono disegnati dal codice. Gli effetti sonori sono WAV sintetici originali inclusi nel progetto: non è necessario scaricare asset esterni.

## Obiettivo

Riattivare **18 moduli** distribuiti in **6 stanze** e raggiungere il nucleo del laboratorio.

Ogni stanza contiene tre macchinari. Quando tutti e tre sono attivi, il portale sulla destra si accende e permette di proseguire.

Il ciclo di gioco è:

1. esplorare la stanza muovendo Nova;
2. avvicinarsi a un modulo spento;
3. aprire l'enigma e trasformare l'equazione;
4. vedere il circuito riattivarsi;
5. ripetere finché il portale non si accende;
6. attraversare il portale e scoprire la stanza successiva.

Non ci sono cronometro, vite o penalità per gli errori.

## Come si gioca

Dal menu principale puoi iniziare o continuare la missione con il pulsante centrale oppure con `Invio` o `Spazio`.

### Esplorazione

| Comando | Azione |
|---|---|
| `WASD` oppure frecce | Muove Nova nella stanza |
| `E` oppure `Spazio` | Interagisce con un modulo vicino o con il portale |
| `Esc` | Torna al menu principale |

Un modulo spento pulsa e mostra un numero. Quello già riparato diventa verde. Avvicinandosi compare un messaggio che indica come interagire.

### Enigmi

All'interno di un enigma:

- l'equazione è rappresentata sopra una bilancia;
- l'obiettivo è **trovare il valore di `x`**, isolandola fino ad arrivare a `x = numero` oppure `numero = x`;
- il giocatore sceglie una delle **tre carte d'azione**;
- l'equazione e la bilancia si aggiornano dopo ogni passaggio.

Durante la risoluzione, la schermata dell'enigma mostra sempre queste regole:

1. ogni operazione va applicata a **entrambi i membri**, cioè a tutti e due i lati dell'uguale; non si può modificare soltanto un lato;
2. si può aggiungere o sottrarre lo stesso numero, oppure lo stesso termine in `x`, su entrambi i membri;
3. si può dividere **ogni termine di entrambi i membri** per lo stesso numero diverso da zero; nel gioco vengono proposte soltanto divisioni esatte per tutti i termini;
4. **Cambia i segni** significa moltiplicare per `-1` ogni termine di entrambi i membri.

Per esempio, per eliminare `+ 2` da `3x + 2 = 14` non si cancella semplicemente il numero: si toglie `2` da entrambi i membri, ottenendo `3x = 12`.

Le carte usano frasi come:

- **Aggiungi 2 — a entrambi i membri**;
- **Togli 4 — da entrambi i membri**;
- **Togli x — da entrambi i membri**;
- **Dividi per 2 — ogni termine di entrambi i membri**;
- **Cambia i segni — moltiplica ogni termine per -1**.

Non è necessario digitare coefficienti o conoscere in anticipo il valore da usare.

Tutte le carte proposte rappresentano trasformazioni che conservano la soluzione. Alcune sono più utili di altre per semplificare l'equazione: il giocatore può provare il proprio percorso, annullare un passaggio oppure ricominciare.

### Aiuto di Bit

All'apertura del **primo enigma** e dopo ogni operazione al suo interno, Bit evidenzia automaticamente la carta consigliata. Dopo **Annulla** o **Ricomincia**, oppure negli enigmi successivi:

- premere **H** oppure **Chiedi a Bit**;
- una carta viene evidenziata in giallo;
- un breve messaggio indica l'azione consigliata.

Il suggerimento viene calcolato dall'equazione corrente, non da una sequenza prefissata. Funziona quindi anche dopo aver scelto un percorso diverso.

| Comando negli enigmi | Azione |
|---|---|
| Mouse | Sceglie una carta o un pulsante |
| `H` | Chiede un suggerimento a Bit |
| **Annulla** | Ripristina l'equazione precedente |
| **Ricomincia** | Ripristina l'enigma iniziale |
| `Esc` | Torna all'esplorazione |

## Le sei stanze

| Stanza | Nome | Moduli | Difficoltà |
|---:|---|---:|---|
| 1 | Atrio dei circuiti | 1–3 | Ripasso |
| 2 | Galleria dei cristalli | 4–6 | Ripasso |
| 3 | Officina dei meccanismi | 7–9 | Allenamento |
| 4 | Tunnel delle correnti | 10–12 | Allenamento |
| 5 | Torre dei segnali | 13–15 | Sfida |
| 6 | Nucleo del laboratorio | 16–18 | Sfida |

### Contenuti matematici

- **Ripasso**: la `x` compare in un solo membro, per esempio `3x + 2 = 14`.
- **Allenamento**: compaiono termini in `x` in entrambi i membri, per esempio `5x - 4 = 2x + 14`.
- **Sfida**: coefficienti maggiori, segni negativi e anche una soluzione negativa, per esempio `5x + 12 = 2x - 3`.

Le 18 equazioni hanno tutte una soluzione intera. Un test dedicato verifica direttamente sia la soluzione dichiarata sia la sua sostituzione nell'equazione iniziale.

Esempio di trasformazione:

```text
3x + 2 = 14
Togli 2 da entrambi i membri
3x = 12
Dividi tutti i termini per 3
x = 4
```

La divisione è disponibile soltanto quando è esatta per tutti i coefficienti e i termini noti.

## Animazioni e feedback

Il prototipo include:

- movimento animato di Nova;
- robot Bit fluttuante;
- moduli luminosi e pulsanti;
- portale animato quando la stanza è completa;
- particelle colorate dopo ogni riparazione;
- effetti sonori per azioni, suggerimenti, errori, riparazioni e portali;
- schermata di successo con soluzione, passaggi e aiuti;
- indicazioni di interazione quando Nova è vicina a un modulo o al portale;
- stanza, difficoltà e numero di moduli attivi visibili durante l'esplorazione.

## Audio

Il gioco include sei effetti sonori brevi, senza musica continua o suoni ripetitivi durante il movimento:

| File in `assets/audio` | Evento |
|---|---|
| `click.wav` | Pulsanti, apertura/chiusura degli enigmi, annullamento e ripristino |
| `card.wav` | Operazione algebrica applicata correttamente |
| `hint.wav` | Suggerimento di Bit |
| `error.wav` | Operazione o interazione non disponibile |
| `success.wav` | Modulo riattivato |
| `portal.wav` | Passaggio alla stanza successiva o al finale |

Gli effetti sono attivi all'avvio. Premere **M** in qualunque schermata per disattivarli o riattivarli; lo stato **Suoni: ON/OFF** è sempre visibile. La preferenza vale per la sessione corrente e non viene salvata.

I file sono WAV mono sintetizzati appositamente per il progetto e riprodotti a volume moderato tramite la funzione `audio` di Macroquad. Vengono incorporati nell'eseguibile, quindi non dipendono dalla cartella di avvio. Se un effetto non può essere decodificato, viene segnalato un errore nella console ma il gioco continua senza quel suono.

## Avvio

È necessario avere installato [Rust e Cargo](https://www.rust-lang.org/tools/install).

Dalla cartella del progetto:

```bash
cargo run
```

Per una versione ottimizzata:

```bash
cargo run --release
```

La finestra iniziale è di 1280 × 720 pixel ed è ridimensionabile. L'orientamento della camera ha un test dedicato per mantenere correttamente allineati grafica e mouse.

## Salvataggio e nuova partita

Il completamento di un modulo viene salvato automaticamente in:

```text
progresso.txt
```

Il file viene creato nella **directory dalla quale viene avviato il programma**. Avviando il gioco con `cargo run` dalla cartella del progetto, si trova accanto a `Cargo.toml`.

Alla riapertura, **Continua la missione** porta alla prima stanza che contiene ancora moduli incompleti.

Il salvataggio contiene soltanto:

- versione del formato;
- elenco dei 18 moduli completati.

Non contiene nomi, account o dati personali. I passaggi intermedi di un enigma non ancora completato non vengono salvati.

Per ricominciare da zero, selezionare **Nuova partita** nel menu e poi **Conferma azzeramento**.

## Test e controlli

Eseguire:

```bash
cargo test
cargo clippy -- -D warnings
```

I test automatici verificano:

- formattazione delle espressioni;
- applicazione delle operazioni a entrambi i membri;
- rifiuto delle divisioni non valide o non esatte;
- cambiamento dei segni;
- correttezza diretta delle soluzioni delle 18 equazioni e dei percorsi di soluzione;
- presenza di tre carte valide, inclusa quella consigliata, in tutte le 27 configurazioni generate per ogni passaggio del percorso consigliato;
- conservazione della soluzione dopo l'applicazione di ciascuna carta proposta;
- ripresa dell'avventura dalla prima stanza incompleta;
- orientamento della camera con origine in alto a sinistra;
- codifica, validazione e conteggio dei progressi.

## Struttura del codice

```text
.
├── assets
│   └── audio           # Sei effetti WAV originali
├── Cargo.toml          # Configurazione Rust e dipendenza Macroquad con audio
├── Cargo.lock          # Versioni esatte delle dipendenze
├── README.md           # Gioco, comandi e documentazione tecnica
├── src
│   ├── main.rs         # Avventura, movimento, stanze, carte e grafica
│   ├── math.rs         # Equazioni, operazioni, esercizi e suggerimenti
│   └── progress.rs     # Salvataggio e validazione dei progressi
└── progresso.txt       # Generato durante il gioco; non versionato
```

### Scelte tecniche

- Il motore matematico è separato dall'interfaccia.
- Ogni membro è rappresentato da coefficienti interi `i64`: `ax + b`.
- Le soluzioni non vengono calcolate con numeri in virgola mobile.
- Le operazioni producono una nuova equazione oppure un errore motivato.
- Le trasformazioni usano controlli contro l'overflow dove necessario.
- Le carte vengono generate a partire dall'equazione corrente.
- Il movimento usa il tempo trascorso tra i frame, così non dipende dalla velocità del computer.
- I progressi vengono validati prima del caricamento.

## Limiti attuali

- La grafica è realizzata con forme geometriche, senza sprite professionali.
- Non sono presenti musica o dialoghi vocali; gli effetti sonori sono sintetici.
- Le stanze cambiano colori e disposizione dei moduli, ma condividono la stessa struttura di base.
- Sono presenti soltanto equazioni con soluzione intera e senza parentesi.
- Il gioco è progettato principalmente per computer con tastiera e mouse.
- Non è disponibile una versione web o mobile configurata.

## Sviluppi consigliati

1. Fare provare la nuova avventura e osservare se movimento, interazione e carte sono compresi senza spiegazioni esterne.
2. Migliorare le animazioni e aggiungere piccoli eventi diversi per ciascuna stanza.
3. Introdurre dialoghi brevi tra Nova e Bit, sempre saltabili.
4. Aggiungere musica di sottofondo, regolazione del volume e opzioni per ridurre le animazioni.
5. Inserire illustrazioni e sprite originali.
6. Espandere il motore con frazioni esatte, parentesi e altri argomenti di terza media.
7. Aggiungere enigmi di proporzioni, percentuali, geometria e piano cartesiano.

La priorità è verificare che il gioco sia **prima piacevole e chiaro**, poi aumentare la quantità di esercizi e contenuti.
