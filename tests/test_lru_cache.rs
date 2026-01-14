/// Tests d'intégration du cache LRU
/// Vérifie :
/// - suppression correcte
/// - rafraîchissement via get
/// - persistance sur disque
use lru_cache::Cache;
use lru_cache::CacheStore;
/// Cas nominal sans persistance
#[test]
fn integration_basic_lru() {
    let cache = Cache::new(2);
    cache.put(1, "a".to_string());
    cache.put(2, "b".to_string());
    cache.get(&1);
    cache.put(3, "c".to_string());
    assert!(cache.get(&2).is_none());
}
/// Cas avec persistance sur fichier
#[test]
fn integration_persistent_lru() {
    let path = "test_cache.txt";

    // nettoyage du fichier
    let _ = std::fs::remove_file(path);

    let cache = Cache::new_persistent(2, path);
    cache.put(1, "a".to_string());
    cache.put(2, "b".to_string());
    cache.get(&1);
    cache.put(3, "c".to_string());
    assert!(cache.get(&2).is_none());
    assert!(std::path::Path::new(path).exists());
}

#[test]
fn integration_reload_from_file() {
    let path = "reload_cache.txt";
    let _ = std::fs::remove_file(path);

    {
        let cache = Cache::new_persistent(2, path);
        cache.put(1, "a".to_string());
        cache.put(2, "b".to_string());
    }

    let cache = Cache::new_persistent(2, path);

    assert_eq!(cache.get(&1), Some("a".to_string()));
    assert_eq!(cache.get(&2), Some("b".to_string()));
}

#[test]
fn integration_lru_order_after_reload() {
    let path = "lru_order.txt";
    let _ = std::fs::remove_file(path);

    {
        let cache = Cache::new_persistent(2, path);
        cache.put(1, "a".to_string());
        cache.put(2, "b".to_string());
        cache.get(&1);
    }

    let cache = Cache::new_persistent(2, path);
    cache.put(3, "c".to_string());

    assert!(cache.get(&2).is_none());
    assert_eq!(cache.get(&1), Some("a".to_string()));
    assert_eq!(cache.get(&3), Some("c".to_string()));
}
