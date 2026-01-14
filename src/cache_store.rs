//! Trait définissant le comportement d'un cache clé/valeur.
//!
//! Ce trait permet de définir différentes implémentations de cache
/// Interface du cache clé/valeur.
///
/// Ce trait définit les méthodes nécessaires pour implémenter un cache clé/valeur.
pub trait CacheStore<K, V> {
    /// Récupère une valeur depuis le cache.
    ///
    /// Retourne `Some(Option<V>)` si la clé est présente
    /// Retourne `None` sinon
    /// L’appel à `get` doit marquer la clé comme **récemment utilisée**.
    fn get(&self, key: &K) -> Option<V>;
    /// Insère ou met à jour une paire clé/valeur dans le cache.
    ///
    /// Si la clé existe déjà :
    ///   - la valeur associée est remplacée
    ///   - l’ancienne valeur est retournée
    ///   - la clé devient la plus récemment utilisée
    ///
    /// Si la clé n’existe pas :
    ///   - la paire est insérée
    ///   - si la capacité maximale est atteinte, l’élément
    ///     le moins récemment utilisé est supprimé
    ///
    /// Retourne :
    /// - `Some(V)` contenant l’ancienne valeur si la clé existait
    /// - `None` si la clé est insérée pour la première fois
    fn put(&self, key: K, value: V) -> Option<V>;
}
