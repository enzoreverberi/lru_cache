use crate::CacheStore;
use crate::Link;
use crate::Node;
use std::cell::RefCell;
use std::fmt::Display;
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::rc::Rc;
use std::str::FromStr;
use std::{collections::HashMap, hash::Hash};

/// Le cache LRU contient une capacité, une liste et une Hashmap le tout en type générique
/// La capacité permet de définir la taille maximale du cache
/// `map` contient :
/// - la valeur associée à la clé
/// - un pointeur vers le nœud correspondant dans la liste LRU
///
/// Le couple HashMap + liste permet :
/// - accès O(1)
/// - mise à jour rapide de l'ordre LRU
/// le RefCell permet la mutabilité interne avec &self au lieu de &mut self
pub struct Cache<K, V> {
    capacity: usize,
    map: RefCell<HashMap<K, (V, Rc<RefCell<Node<K>>>)>>,
    head: RefCell<Link<K>>,
    tail: RefCell<Link<K>>,
    file_path: Option<String>,
}

/// Implémentation pour K et V de Display afin de pouvoir écrire dans le fichier
impl<K, V> Cache<K, V>
where
    K: Eq + Hash + Clone + Display + FromStr,
    V: Display + FromStr,
{
    /// Création du cache LRU
    pub fn new(size: usize) -> Self {
        Self {
            capacity: size,
            map: RefCell::new(HashMap::new()),
            head: RefCell::new(None),
            tail: RefCell::new(None),
            file_path: None,
        }
    }

    /// Création du cache LRU persistant dans un fichier
    pub fn new_persistent(size: usize, path: &str) -> Self {
        let cache = Self {
            capacity: size,
            map: RefCell::new(HashMap::new()),
            head: RefCell::new(None),
            tail: RefCell::new(None),
            file_path: Some(path.to_string()),
        };
        cache.load_from_file();
        cache
    }

    /// Ajoute une clé en fin de liste (élément le plus récemment utilisé)
    /// Retourne le noeud créé pour être stocké dans la HashMap
    fn push_back(&self, key: K) -> Rc<RefCell<Node<K>>> {
        let new_node = Rc::new(RefCell::new(Node {
            key,
            prev: None,
            next: None,
        }));

        let mut tail = self.tail.borrow_mut();

        match tail.take() {
            Some(old_tail) => {
                old_tail.borrow_mut().next = Some(new_node.clone());
                new_node.borrow_mut().prev = Some(old_tail);
                *tail = Some(new_node.clone());
            }
            None => {
                *self.head.borrow_mut() = Some(new_node.clone());
                *tail = Some(new_node.clone());
            }
        }

        new_node
    }

    /// Déplace un noeud existant en fin de liste
    /// Utilisé lors d'un get ou d'un put sur une clé existante
    fn move_to_tail(&self, node: Rc<RefCell<Node<K>>>) {
        if let Some(tail) = self.tail.borrow().as_ref() {
            // Si le noeud est déjà le plus récent on ne fait rien
            if Rc::ptr_eq(&node, tail) {
                return;
            }
        }

        self.detach(&node);
        self.attach_to_tail(node);
    }

    /// Détache un noeud de la liste chaînée sans le détruire
    /// Met à jour correctement head / tail selon la position
    fn detach(&self, node: &Rc<RefCell<Node<K>>>) {
        let mut n = node.borrow_mut();
        // A <-> B <-> C <-> D
        // si on détache C
        // A <-> B <-> D

        if let Some(prev) = n.prev.take() {
            prev.borrow_mut().next = n.next.clone();
        } else {
            *self.head.borrow_mut() = n.next.clone();
        }

        if let Some(next) = n.next.take() {
            next.borrow_mut().prev = n.prev.clone();
        } else {
            *self.tail.borrow_mut() = n.prev.clone();
        }
    }

    /// Attache un noeud à la fin de la liste chaînée
    /// Met à jour correctement head / tail selon la position
    fn attach_to_tail(&self, node: Rc<RefCell<Node<K>>>) {
        // Exemple :
        // Avant : A <-> B <-> D
        // Après  : A <-> B <-> D <-> C
        // Le nouveau noeud est mis dans la tail, il va connaitre son précédent et n'a pas de suivant
        // parce qu'il est dernier
        node.borrow_mut().prev = self.tail.borrow().clone();
        node.borrow_mut().next = None;

        // Si la liste n'était pas vide, on met à jour le suivant du dernier noeud
        if let Some(tail) = self.tail.borrow().as_ref() {
            tail.borrow_mut().next = Some(node.clone());
        } else {
            // si la liste était vide, le nouveau noeud est aussi le premier
            *self.head.borrow_mut() = Some(node.clone());
        }
        // le noeud est maintenant le plus récent
        *self.tail.borrow_mut() = Some(node);
    }

    /// Supprime l'élément le moins récemment utilisé (en haut de la liste)
    /// Appelé lorsque la capacité maximale est atteinte
    fn delete_lru(&self) {
        let lru = self.head.borrow_mut().take().expect("Cache vide");
        let key = lru.borrow().key.clone();

        self.detach(&lru);
        self.map.borrow_mut().remove(&key);
    }

    /// Permet d'enregistrer le cache dans un fichier
    fn save_to_file(&self) {
        let Some(path) = &self.file_path else {
            return;
        };

        let map = self.map.borrow();
        let mut file = File::create(path).expect("Impossible de créer le fichier");

        let mut current = self.head.borrow().clone();
        while let Some(node) = current {
            let key = node.borrow().key.clone();
            if let Some((value, _)) = map.get(&key) {
                let _ = writeln!(file, "{}={}", key, value);
            }
            current = node.borrow().next.clone();
        }
    }

    fn load_from_file(&self)
    where
        K: FromStr,
        V: FromStr,
    {
        let Some(path) = &self.file_path else {
            return;
        };

        let file = match File::open(path) {
            Ok(f) => f,
            Err(_) => return, // fichier inexistant = cache vide
        };

        let reader = BufReader::new(file);

        for line in reader.lines().flatten() {
            if self.map.borrow().len() >= self.capacity {
                break;
            }

            if let Some((k, v)) = line.split_once('=') {
                if let (Ok(key), Ok(value)) = (k.parse::<K>(), v.parse::<V>()) {
                    let node = self.push_back(key.clone());
                    self.map.borrow_mut().insert(key, (value, node));
                }
            }
        }
    }
}

impl<K, V> CacheStore<K, V> for Cache<K, V>
where
    K: Eq + Hash + Clone + Display + FromStr,
    V: Display + Clone + FromStr,
{
    // Bonus point, take &self instead
    /// Récupération d'une valeur dans le cache
    /// Retourne un `Ref<V>` pour respecter le borrow checker
    /// Option<> => Option pour gérer le cas où la clé n'existe pas
    fn get(&self, key: &K) -> Option<V> {
        let (value, node) = {
            let map = self.map.borrow();
            let (v, node) = map.get(key)?;
            (v.clone(), node.clone())
        };

        self.move_to_tail(node);

        // persistance
        self.save_to_file();

        // retour valeur
        Some(value)
    }

    /// Ajout d'une clé et d'une valeur au cache
    /// Si la clé existe déjà on remplace la valeur et on met à jour l'ordre de la liste
    /// Si le cache est plein, on enlève la plus ancienne, et on met à jour l'ordre de la liste
    fn put(&self, key: K, value: V) -> Option<V> {
        if let Some(old) = {
            let mut map = self.map.borrow_mut();
            map.get_mut(&key).map(|(v, node)| {
                let old = std::mem::replace(v, value.clone()); // clone ici
                (old, node.clone())
            })
        } {
            let (old, node) = old;
            self.move_to_tail(node);
            self.save_to_file();
            return Some(old);
        }

        // gérer la suppression si cache plein
        if self.map.borrow().len() == self.capacity {
            self.delete_lru();
        }

        let node = self.push_back(key.clone());
        self.map.borrow_mut().insert(key, (value, node));

        self.save_to_file();
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CacheStore;

    #[test]
    fn test_lru_cache() {
        let cache = Cache::new(3);

        cache.put("A".to_string(), "value_a".to_string());
        cache.put("B".to_string(), "value_b".to_string());
        cache.put("C".to_string(), "value_c".to_string());
        cache.put("D".to_string(), "value_d".to_string());

        // Cache == [B, C, D]
        assert!(cache.get(&"A".to_string()).is_none());

        assert_eq!(cache.get(&"D".to_string()), Some("value_d".to_string()));
        // Cache == [B, C, D]

        assert_eq!(cache.get(&"B".to_string()), Some("value_b".to_string()));
        // Cache == [C, D, B]

        assert_eq!(cache.get(&"C".to_string()), Some("value_c".to_string()));
        // Cache == [D, B, C]

        assert!(cache.get(&"X".to_string()).is_none());
        // Cache == [D, B, C]

        cache.put("A".to_string(), "value_a".to_string());

        let previous = cache.put("A".to_string(), "value_A".to_string());
        assert_eq!(previous, Some("value_a".to_string()));
        // Cache == [B, C, A]

        cache.put("X".to_string(), "value_x".to_string());
        // Cache == [C, A, X]

        assert!(cache.get(&"B".to_string()).is_none());
        assert!(cache.get(&"D".to_string()).is_none());
        // Cache == [C, A, X]
    }

    #[test]
    fn test_get_missing_key_does_not_change_lru() {
        let cache = Cache::new(2);

        cache.put("A".to_string(), "a".to_string());
        cache.put("B".to_string(), "b".to_string());

        // get sur clé absente
        assert!(cache.get(&"X".to_string()).is_none());

        // Dépassement → A doit partir
        cache.put("C".to_string(), "c".to_string());

        assert!(cache.get(&"A".to_string()).is_none());
    }

    #[test]
    // teste des potentiels bugs sur le head / tail
    fn test_capacity_one() {
        let cache = Cache::new(1);

        cache.put("A".to_string(), "a".to_string());
        assert_eq!(cache.get(&"A".to_string()), Some("a".to_string()));

        cache.put("B".to_string(), "b".to_string());

        assert!(cache.get(&"A".to_string()).is_none());
        assert_eq!(cache.get(&"B".to_string()), Some("b".to_string()));
    }
}
