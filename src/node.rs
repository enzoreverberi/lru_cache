use std::cell::RefCell;
use std::rc::Rc;

/// Type alias pour un lien dans la liste doublement chaînée LRU.
///
/// Utilise Rc pour permettre plusieurs références vers un même noeud,
/// et RefCell pour autoriser la mutabilité interne en respectant le borrow checker de Rust.
pub type Link<K> = Option<Rc<RefCell<Node<K>>>>;

/// Noeud de la liste doublement chaînée utilisée pour gérer l'ordre LRU.
///
/// Chaque noeud contient :
/// - la clé associée à une entrée du cache
/// - un lien vers le noeud précédent
/// - un lien vers le noeud suivant
pub struct Node<K> {
    pub key: K,
    pub prev: Link<K>,
    pub next: Link<K>,
}
