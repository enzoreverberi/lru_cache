//! # LRU Cache
//!
//! Cette crate fournit une implémentation générique d’un **cache LRU**
//!
//! ## Principe
//!
//! Le cache conserve les éléments les plus récemment utilisés jusqu’à une capacité max.
//! Lorsqu’elle est atteinte, l’élément le moins récemmentutilisé est supprimé.
//!
//! ## Complexité
//!
//! - `get` : O(1)
//! - `put` : O(1)
//!
//! ## Exemple d’utilisation
//!
//! ```rust
//! use lru_cache::Cache;
//! use lru_cache::CacheStore;
//! use lru_cache::Link;
//! use lru_cache::Node;
//!
//! let mut cache = Cache::new(2);
//!
//! cache.put("a".to_string(), 1);
//! cache.put("b".to_string(), 2);
//!
//! // Rafraîchit "a"
//! assert_eq!(cache.get(&"a".to_string()), Some(1));
//!
//!
//! // "b" est supprimé
//! cache.put("c".to_string(), 3);
//!
//! assert!(cache.get(&"b".to_string()).is_none());
//!
//!
//!
//! ```
//! ## Exemple d’utilisation avec un fichier persistant
//!
//! ```rust
//! use lru_cache::Cache;
//! use lru_cache::CacheStore;
//! use lru_cache::Link;
//! use lru_cache::Node;
//!
//! let path = "test_cache.txt";
//! let _ = std::fs::remove_file(path);
//! let cache = Cache::new_persistent(2, path);
//! cache.put(1, "a".to_string());
//! cache.put(2, "b".to_string());
//! cache.get(&1);
//! cache.put(3, "c".to_string());
//! assert!(cache.get(&2).is_none());
//! assert!(std::path::Path::new(path).exists());
//! ```
mod cache;
mod cache_store;
mod node;
pub use cache::Cache;
pub use cache_store::CacheStore;
pub use node::Link;
pub use node::Node;
