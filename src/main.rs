// Configuration:
// Saat kita membuat aplikasi, kita pasti tidak akan pernah menulis konfigurasi langsung di kode aplikasi rust kita
// Contoh saja missal kita perlu melakukan koneksi ke database dari aplikasi yang kita buat
// Saat di computer pribadi lokasi database mungkin sama dengan lokasi aplikasi, namun Ketika nanti aplikasi berjalan di server, lokasi database pun bisa berbeda
// Dengan demikian, konfigurasi aplikasi tidak bisa kita tulis (hardcode) di dalam kode program
// Kita butuh menyimpan konfigurasi aplikasi terpisah dari aplikasi kita 

// Configuration Library:
// Biasanya, ada banyak sekali lokasi untuk menyimpan konfigurasi, missal di environment variable system operasi, atau di fie (json, xml, ini, toml dan lain lain)
// Sayangnya, Rust tidak menyediakan standard library untuk membaca konfigurasi, oleh karena itu, kita perlu library untuk configuration

// Config Library:
// Salah satu library yang popular untuk management configuration adalah library Config
// https://crates.io/crates/config
// https://github.com/rust-cli/config-rs
// Config merupakan library yang OpenSource dan juga gratis, sehingga bisa kita gunakan secara bebas di aplikasi yang kita buat
// Config mendukung banyak jenis konfigurasi file, seperti json, toml ini, ron json5 dan lain lain

// Untuk menggunakan library config kita cukup menambahkan crates config dengan cara 
// cargo add config ////////////////

use std::{collections::HashMap, env::set_var};

use config::{Case, Config, Environment, File, FileFormat, Map};

fn main() {
    println!("Hello, world!");
}

// Config Struct 
// Config library memiliki setuct bernama Config, yang digunakan sebagai struct utama untuk melakukan manajemen konfigurasi
// Kita bisa membuat object Config, lalu kita bisa menambahkan sumber konfigurasi dari beberapa tempat
// https://docs.rs/config/latest/config/struct.Config.html
// Struct Confih juga memiliki banyak method yang bisa kita gunakan untuk mendapatkan informasi konfigurasi dengan prefix get_

#[test]
fn test_config() {
    let config = Config::builder().build().unwrap();

    assert!(config.get_string("APP_NAME").is_err());
}

// Environment Variable:
// Enevironment Variable adalah salah satu tempat yang umum digunakan untuk menyimpan konfigurasi
// Hal ini karena bisa mudah tanpa harus membuat file apapun, kita cukup tambahkan environment variable pada sistem operasi yang kita gunakan
// Untuk mengambil data dari env variable, kia bisa gunakan struct Environment
// https://docs.rs/config/latest/config/struct.Environment.html

// Case:
// Secara default, key di environment variable akan diubah menjadi lower_snake
// Jika kita ingin mengubahnya, kita bisa ubah field convert_case pada Environment dengan enum Case sesuai yang kita mau
// https://docs.rs/config/latest/config/enum.Case.html

// Mengubah Env Variable:
// Cara mengubah env variable berbeda beda untuk tiap sistem operasi
// Di linux/Mac, kita bisa gunakan perintah:
// export NAMA_KEY=Value
// Di Windows, kita bisa gunakan perintah"
// set NAMA_KEY "Value"

// Testing Env Variable
// Atay, jika untuk testing, kita bisa manfaat kan function set_var di Rust
// https://doc.rust-lang.org/std/env/fn.set_var.html
// Tapi ini hanya akan berubah di kode program saja bukan beneran di sistem operasi

#[test]
fn test_config_env() {
    let sv: fn(p: &'static str, v: &'static str) -> () = |p: &'static str, v: &'static str| {
        unsafe{
        set_var(p, v);
        }
        return ()
    };

    let d1: [[&'static str; 3]; 4] = [ ["DB_HOST", "localhost", "db_host"], ["DB_PORT", "5432", "db_port"], ["DB_USER", "Faiz", "db_user"], ["DB_PASS", "rahasia", "db_pass"]];
    for data in &d1 {
        sv(data[0], data[1])
    }

    let config = Config::builder()
    .add_source(Environment::default().convert_case(Case::Snake))
    .build()
    .unwrap();

    for data in &d1 {
        println!("ini adalah status untuk key: {} dengan: {}", data[0], config.get_string(data[2]).unwrap())
    }
}

// JSON
// Config juga bisa digunakan untuk mengambil konfigurasi dari file JSON
// Kita bisa menggunakan struct file untuk menentukan lokasi file konfigurasinya
// https://docs.rs/config/latest/config/struct.File.html
// Dan menggunakan enum FileFormat::Json\

#[test]
fn test_config_dari_json() {
    let d1: [&'static str; 6] = ["name", "database.port", "database.name", "database.username", "database.host", "database.password"];

    let config = Config::builder()
    .add_source(File::new("application.json", FileFormat::Json))
    .build()
    .unwrap();

    for data in &d1 {
        println!("ini adalah value dari : {} -> {}", data, config.get_string(data).unwrap())
    }
}

// YAML
// Config juga bisa untuk mengambil konfigurasi dari file YAML
// kita bisa menggunakan struct File untuk menentukan lokasi file konfigurasinya
// https://docs.rs/config/latest/config/struct.File.html
// Dan menggunakan enum FileFormat::Yaml

#[test]
fn test_config_dari_yaml() {
    let d1: [&'static str; 6] = ["name", "database.port", "database.name", "database.username", "database.host", "database.password"];

    let config = Config::builder()
    .add_source(File::new("application.yaml", FileFormat::Yaml))
    .build()
    .unwrap();

    for data in &d1 {
        println!("ini adalah value dari : {} -> {}", data, config.get_string(data).unwrap())
    }
}

// TOML
// Config juga bisa untuk mengambil konfigurasi dari file TOML
// kita bisa menggunakan struct File untuk menentukan lokasi file konfigurasinya
// https://docs.rs/config/latest/config/struct.File.html
// Dan menggunakan enum FileFormat::Toml

#[test]
fn test_config_dari_toml() {
    let d1: [&'static str; 6] = ["name", "database.port", "database.name", "database.username", "database.host", "database.password"];

    let config = Config::builder()
    .add_source(File::new("application.toml", FileFormat::Toml))
    .build()
    .unwrap();

    for data in &d1 {
        println!("ini adalah value dari : {} -> {}", data, config.get_string(data).unwrap())
    }
}

// Deserialization
// Config bisa diintegrasikan dengan Library Serde untuk mengkonversi data dari format yang kita gunakan menjadi Object Struct
// Kita bisa gunakan method try_deserialize() di Config
// https://docs.rs/config/latest/config/struct.Config.html#method.try_deserialize

use serde::Deserialize;
#[derive(Debug, Deserialize)]
pub struct AppConfig {
    name: String,
    database: DatabaseConfig
}

#[derive(Debug, Deserialize)]
pub struct DatabaseConfig {
    host: String,
    port: i32,
    name: String,
    username: String,
    password: String
}

impl AppConfig{
    fn info(&self) -> () {
        println!("ini adalah value dari : name -> {}", self.name,);
        println!("ini adalah value dari d.host :  -> {}", self.database.host);
        println!("ini adalah value dari : d.port -> {}", self.database.port);
        println!("ini adalah value dari : d.name -> {}", self.database.name);
        println!("ini adalah value dari : d.username -> {}", self.database.username);
        println!("ini adalah value dari : d.password -> {}", self.database.password);

        return ()
    }
}



#[test]
fn test_config_dari_json_ke_struct() {
    let d1: [&'static str; 6] = ["name", "database.port", "database.name", "database.username", "database.host", "database.password"];

    let config = Config::builder()
    .add_source(File::new("application.json", FileFormat::Json))
    .build()
    .unwrap();

    let app_config: AppConfig = config.try_deserialize().unwrap();

    app_config.info();
   
}