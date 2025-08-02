# 🇳🇱 nl-rs-greetings

A minimal Rust CLI tool that greets people in Dutch and logs the greeting with a timestamp.  
Built as part of my journey to learn Rust.  

---

## ✨ Features

- Greets a person in Dutch (`Goedemorgen, Indam! 👋`)
- Logs greetings with RFC3339 timestamp
- Saves data to a local JSON file
- Lists all past greetings with `list` command

---

## 🧪 Usage

### Greet someone:
```
cargo run -- greet Indam
```

### List previous greetings:
```
cargo run -- list
```
