# Nova e il Laboratorio delle Equazioni

Gioco matematico grafico in **Rust**, rivolto in particolare a studentesse e studenti di **terza media**. È un'avventura a enigmi: Nova esplora un laboratorio spento insieme al piccolo robot Bit e deve riattivare i macchinari risolvendo equazioni di primo grado.

La grafica 2D usa [Macroquad](https://macroquad.rs/). Personaggi, ambienti e animazioni sono disegnati dal codice, quindi il prototipo non richiede asset esterni.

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
- il giocatore sceglie una delle **tre carte d'azione**;
- l'operazione viene applicata realmente a entrambi i membri;
- l'equazione e la bilancia si aggiornano;
- l'obiettivo è arrivare a `x = numero`.

Le carte usano frasi come:

- **Aggiungi 2 — a entrambi i membri**;
- **Togli 4 — da entrambi i membri**;
- **Togli x — da entrambi i membri**;
- **Dividi per 2 — tutti i termini**;
- **Cambia i segni — moltiplica per -1**.

Non è necessario digitare coefficienti o conoscere in anticipo il valore da usare.

Tutte le carte proposte rappresentano trasformazioni matematicamente valide. Alcune sono più utili di altre per semplificare l'equazione: il giocatore può provare il proprio percorso, annullare un passaggio oppure ricominciare.

### Aiuto di Bit

Durante il **primo enigma**, Bit evidenzia automaticamente la carta consigliata a ogni passaggio. Negli enigmi successivi:

- premere **H** oppure **Chiedi a Bit**;
- una carta viene evidenziata in giallo;
- un breve messaggio spiega l'azione consigliata.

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

Le 18 equazioni sono controllate manualmente e, in questa versione, hanno tutte una soluzione intera.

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
- schermata di successo con soluzione, passaggi e aiuti;
- indicazioni contestuali soltanto quando Nova è vicina a un elemento interattivo;
- missione e numero di moduli attivi sempre visibili.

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
- correttezza delle 18 equazioni e dei percorsi di soluzione;
- presenza di tre carte valide, inclusa quella consigliata, in ogni passaggio previsto;
- ripresa dell'avventura dalla prima stanza incompleta;
- orientamento della camera con origine in alto a sinistra;
- codifica, validazione e conteggio dei progressi.

## Struttura del codice

```text
.
├── Cargo.toml          # Configurazione Rust e dipendenza Macroquad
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
- Non sono ancora presenti musica, effetti sonori o dialoghi vocali.
- Le stanze cambiano colori e disposizione dei moduli, ma condividono la stessa struttura di base.
- Sono presenti soltanto equazioni con soluzione intera e senza parentesi.
- Il gioco è progettato principalmente per computer con tastiera e mouse.
- Non è disponibile una versione web o mobile configurata.

## Sviluppi consigliati

1. Fare provare la nuova avventura e osservare se movimento, interazione e carte sono compresi senza spiegazioni esterne.
2. Migliorare le animazioni e aggiungere piccoli eventi diversi per ciascuna stanza.
3. Introdurre dialoghi brevi tra Nova e Bit, sempre saltabili.
4. Aggiungere audio disattivabile e opzioni per ridurre le animazioni.
5. Inserire illustrazioni e sprite originali.
6. Espandere il motore con frazioni esatte, parentesi e altri argomenti di terza media.
7. Aggiungere enigmi di proporzioni, percentuali, geometria e piano cartesiano.

La priorità è verificare che il gioco sia **prima piacevole e chiaro**, poi aumentare la quantità di esercizi e contenuti.
