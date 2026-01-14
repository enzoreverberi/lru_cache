//! Exemple d’utilisation du cache LRU.
//!
//! Ce binaire démontre :
//! - l’insertion de valeurs
//! - la suppression automatique
//! - le rafraîchissement via `get`
//! - la persistence dans un fichier sur le disque

use lru_cache::Cache;
use lru_cache::CacheStore;
fn main() {
    // Création d'un cache LRU de taille 3
    let cache = Cache::new(3);

    println!("== Insertion des valeurs ==");
    cache.put("A".to_string(), "value_a".to_string());
    cache.put("B".to_string(), "value_b".to_string());
    cache.put("C".to_string(), "value_c".to_string());

    println!(
        "A -> {:?}",
        cache.get(&"A".to_string()).map(|v| v.to_string())
    );
    println!(
        "B -> {:?}",
        cache.get(&"B".to_string()).map(|v| v.to_string())
    );
    println!(
        "C -> {:?}",
        cache.get(&"C".to_string()).map(|v| v.to_string())
    );

    println!("\n== Surcharge de la capacité du cache ==");
    // "A" est le plus ancien
    cache.put("D".to_string(), "value_d".to_string());

    println!(
        "A -> {:?}",
        cache.get(&"A".to_string()).map(|v| v.to_string())
    );
    println!(
        "B -> {:?}",
        cache.get(&"B".to_string()).map(|v| v.to_string())
    );
    println!(
        "C -> {:?}",
        cache.get(&"C".to_string()).map(|v| v.to_string())
    );
    println!(
        "D -> {:?}",
        cache.get(&"D".to_string()).map(|v| v.to_string())
    );

    println!("\n== Rafraichissement du cache ==");
    // Accéder à B le rend le plus récent
    cache.get(&"B".to_string());

    // Insertion d'une nouvelle valeur -> C disparaît
    cache.put("E".to_string(), "value_e".to_string());

    println!(
        "B -> {:?}",
        cache.get(&"B".to_string()).map(|v| v.to_string())
    );
    println!(
        "C -> {:?}",
        cache.get(&"C".to_string()).map(|v| v.to_string())
    );
    println!(
        "D -> {:?}",
        cache.get(&"D".to_string()).map(|v| v.to_string())
    );
    println!(
        "E -> {:?}",
        cache.get(&"E".to_string()).map(|v| v.to_string())
    );
    // On se retrouve avec [B, D, E]

    println!("================== Persistence ========================");
    // Création d'un cache LRU de taille 3 avec l'enregistrement du cache
    let cache: Cache<String, String> = Cache::new_persistent(3, "cache.txt");
    println!("\n== Avant insertion des valeurs ==");
    println!(
        "B -> {:?}",
        cache.get(&"B".to_string()).map(|v| v.to_string())
    );
    println!(
        "D -> {:?}",
        cache.get(&"D".to_string()).map(|v| v.to_string())
    );
    println!(
        "E -> {:?}",
        cache.get(&"E".to_string()).map(|v| v.to_string())
    );

    println!("\n== Insertion des valeurs ==");
    cache.put("A".to_string(), "value_a".to_string());
    cache.put("B".to_string(), "value_b".to_string());
    cache.put("C".to_string(), "value_c".to_string());
    // Cache == [A, B, C]

    println!(
        "A -> {:?}",
        cache.get(&"A".to_string()).map(|v| v.to_string())
    );
    println!(
        "B -> {:?}",
        cache.get(&"B".to_string()).map(|v| v.to_string())
    );
    println!(
        "C -> {:?}",
        cache.get(&"C".to_string()).map(|v| v.to_string())
    );
    // Cache == [A, B, C]

    println!("\n== Surcharge de la capacité du cache ==");
    // "A" est le plus ancien
    cache.put("D".to_string(), "value_d".to_string());

    println!(
        "A -> {:?}",
        cache.get(&"A".to_string()).map(|v| v.to_string())
    );
    println!(
        "B -> {:?}",
        cache.get(&"B".to_string()).map(|v| v.to_string())
    );
    println!(
        "C -> {:?}",
        cache.get(&"C".to_string()).map(|v| v.to_string())
    );
    println!(
        "D -> {:?}",
        cache.get(&"D".to_string()).map(|v| v.to_string())
    );
    // On se retrouve avec [B, C, D]

    println!("\n== Rafraichissement du cache ==");
    // Accéder à B le rend le plus récent
    cache.get(&"B".to_string());
    // Cache == [C, D, B]

    // Insertion d'une nouvelle valeur -> C disparaît
    cache.put("E".to_string(), "value_e".to_string());
    // Cache == [D, B, E]

    println!(
        "B -> {:?}",
        cache.get(&"B".to_string()).map(|v| v.to_string())
    );
    println!(
        "C -> {:?}",
        cache.get(&"C".to_string()).map(|v| v.to_string())
    );
    println!(
        "D -> {:?}",
        cache.get(&"D".to_string()).map(|v| v.to_string())
    );
    println!(
        "E -> {:?}",
        cache.get(&"E".to_string()).map(|v| v.to_string())
    );
    // Cache == [B, D, E]
}
