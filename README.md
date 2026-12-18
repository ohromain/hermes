# Hermes

Un serveur de chat TCP minimaliste en Rust 🦀

![Rust](https://img.shields.io/badge/Rust-2024-CE422B?logo=rust&logoColor=white)
![Licence](https://img.shields.io/badge/Licence-MIT-green)


> [!CAUTION]
> Ce projet n'a pas vocation à être mis en production : il a été réalisé avant tout dans un but d'apprentissage.


> [!NOTE]
> Hermes a d'abord été écrit en Go, puis réécrit en Rust. La version Go est toujours disponible sur la branche [`go`](https://github.com/ohromain/hermes/tree/go).


## Prérequis

- [Rust](https://www.rust-lang.org/tools/install) 1.85 ou supérieur (édition 2024)
- `nc` (netcat) pour se connecter, ou n'importe quel client TCP


## Utilisation

Lancer le serveur, puis saisir le port d'écoute quand il est demandé :

```sh
cargo run
```

Se connecter au chat depuis la même machine (en remplaçant `8090` par le port choisi) :

```sh
nc localhost 8090
```

- Choisir un pseudo
- Écrire un message : tout le monde le reçoit
- Fermer la connexion (`Ctrl+C` dans `nc`) pour quitter le chat sans arrêter le serveur pour les autres

> [!NOTE]
> Le serveur écoute uniquement sur `127.0.0.1` : on ne peut s'y connecter que depuis la machine qui le fait tourner.


## Structure

```
src/
├── main.rs      demande le port et démarre le serveur
├── server.rs    accepte les connexions, un thread par client
├── session.rs   demande un pseudo, puis lit les messages du client
├── room.rs      liste des connectés et envoi des messages aux autres
└── ui.rs        bannière, messages du chat et journal du serveur
```


## Licence

Distribué sous licence MIT. Voir le fichier [LICENSE](LICENSE) pour plus de détails.


## Auteurs

- [@ohromain](https://www.github.com/ohromain)
