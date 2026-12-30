// Source of truth: v3/docs/testsuite.md > kernel::categories
use std::collections::HashMap;

use strsim::normalized_levenshtein;

/// Validate a hex color on the form `#RRGGBB` (for admin form input).
pub fn is_valid_color(color: &str) -> bool {
    let bytes = color.as_bytes();
    bytes.len() == 7
        && bytes[0] == b'#'
        && bytes[1..].iter().all(|b| b.is_ascii_hexdigit())
}

#[derive(Debug, Clone, PartialEq)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub color: String, // hex, e.g. "#FF0000"
}

#[derive(Debug, Clone, Default)]
pub struct CategoryDict {
    categories: Vec<Category>,
    product_to_category: HashMap<String, i64>, // product_name -> category_id
    next_id: i64,
}

impl CategoryDict {
    pub fn new() -> Self {
        Self {
            categories: Vec::new(),
            product_to_category: HashMap::new(),
            next_id: 1,
        }
    }

    /// Create a category, or return the existing one if the name is taken.
    pub fn create_category(&mut self, name: &str, color: &str) -> Category {
        if let Some(pos) = self.categories.iter().position(|c| c.name == name) {
            return self.categories[pos].clone();
        }
        let cat = Category {
            id: self.next_id,
            name: name.to_string(),
            color: color.to_string(),
        };
        self.next_id += 1;
        self.categories.push(cat.clone());
        cat
    }

    /// Map a product name to a category.
    pub fn assign_product_to_category(&mut self, product_name: &str, category_id: i64) {
        self.product_to_category
            .insert(product_name.to_string(), category_id);
    }

    /// Look up the category assigned to a product name.
    pub fn get_product_category(&self, product_name: &str) -> Option<&Category> {
        let cat_id = self.product_to_category.get(product_name)?;
        self.categories.iter().find(|c| c.id == *cat_id)
    }

    /// List all product names assigned to a given category.
    pub fn get_products_in_category(&self, category_id: i64) -> Vec<String> {
        self.product_to_category
            .iter()
            .filter(|(_, &cid)| cid == category_id)
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// Remove a category and all its product mappings.
    pub fn delete_category(&mut self, category: &Category) {
        // Remove all product → category mappings for this category.
        self.product_to_category
            .retain(|_, &mut cid| cid != category.id);
        self.categories.retain(|c| c.id != category.id);
    }

    /// Rename a category in place. Products keep their mapping via id.
    pub fn rename_category(&mut self, category_id: i64, new_name: &str) {
        if let Some(cat) = self.categories.iter_mut().find(|c| c.id == category_id) {
            cat.name = new_name.to_string();
        }
    }

    /// All categories, in creation order (admin category list).
    pub fn list_all(&self) -> &[Category] {
        &self.categories
    }

    /// Change a category's color. No-op if category not found.
    pub fn set_color(&mut self, category_id: i64, color: &str) {
        if let Some(cat) = self.categories.iter_mut().find(|c| c.id == category_id) {
            cat.color = color.to_string();
        }
    }

    /// Move a product's mapping when the product itself is renamed.
    pub fn rename_product(&mut self, old_name: &str, new_name: &str) {
        if let Some(cat_id) = self.product_to_category.remove(old_name) {
            self.product_to_category.insert(new_name.to_string(), cat_id);
        }
    }

    /// Remove a product's category mapping (product deleted or uncategorized).
    pub fn unassign_product(&mut self, product_name: &str) {
        self.product_to_category.remove(product_name);
    }

    /// Fuzzy-find product names that match the query.
    /// Matches if the query is a case-insensitive substring, or
    /// if the normalized Levenshtein similarity is above 0.6.
    pub fn fuzzy_find(&self, product_name: &str) -> Vec<String> {
        let query = product_name.to_lowercase();
        self.product_to_category
            .keys()
            .filter(|name| {
                let lower = name.to_lowercase();
                // Fast path: substring match catches partial typing.
                if lower.contains(&query) {
                    return true;
                }
                // Slow path: fuzzy match catches typos.
                normalized_levenshtein(&query, &lower) > 0.6
            })
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_category() {
        let mut dict = CategoryDict::new();
        let cat = dict.create_category("Drikke", "#FF0000");
        assert_eq!(cat.name, "Drikke");
        assert_eq!(cat.color, "#FF0000");
    }

    #[test]
    fn test_create_duplicate_category_returns_existing() {
        let mut dict = CategoryDict::new();
        let first = dict.create_category("Drikke", "#FF0000");
        let first_id = first.id;
        let second = dict.create_category("Drikke", "#00FF00");
        assert_eq!(first_id, second.id, "should return existing, not create new");
        assert_eq!(second.color, "#FF0000", "should keep original color");
    }

    #[test]
    fn test_assign_product_to_category() {
        let mut dict = CategoryDict::new();
        let cat = dict.create_category("Drikke", "#FF0000");
        dict.assign_product_to_category("Cola", cat.id);
        assert!(dict.get_product_category("Cola").is_some());
    }

    #[test]
    fn test_get_product_category() {
        let mut dict = CategoryDict::new();
        let cat = dict.create_category("Snacks", "#00FF00");
        dict.assign_product_to_category("Snickers", cat.id);
        let found = dict.get_product_category("Snickers");
        assert!(found.is_some());
        assert_eq!(found.unwrap().name, "Snacks");
    }

    #[test]
    fn test_get_products_in_category() {
        let mut dict = CategoryDict::new();
        let drinks = dict.create_category("Drikke", "#FF0000");
        let snacks = dict.create_category("Snacks", "#00FF00");
        dict.assign_product_to_category("Cola", drinks.id);
        dict.assign_product_to_category("Fanta", drinks.id);
        dict.assign_product_to_category("Snickers", snacks.id);
        let products = dict.get_products_in_category(drinks.id);
        assert_eq!(products.len(), 2);
        assert!(products.contains(&"Cola".to_string()));
        assert!(products.contains(&"Fanta".to_string()));
    }

    #[test]
    fn test_delete_category_removes_mappings() {
        let mut dict = CategoryDict::new();
        let cat = dict.create_category("Drikke", "#FF0000");
        let cat_clone = cat.clone();
        dict.assign_product_to_category("Cola", cat.id);
        dict.delete_category(&cat_clone);
        assert!(dict.get_product_category("Cola").is_none());
    }

    #[test]
    fn test_rename_category() {
        let mut dict = CategoryDict::new();
        let cat = dict.create_category("Drikke", "#FF0000");
        dict.rename_category(cat.id, "Beverages");
        // Should still find products mapped to this category
        dict.assign_product_to_category("Cola", cat.id);
        let found = dict.get_product_category("Cola");
        assert!(found.is_some());
        assert_eq!(found.unwrap().name, "Beverages");
    }

    #[test]
    fn test_fuzzy_find_product_matches() {
        let mut dict = CategoryDict::new();
        let cat = dict.create_category("Drikke", "#FF0000");
        dict.assign_product_to_category("Coca-Cola", cat.id);
        dict.assign_product_to_category("Fanta", cat.id);
        let matches = dict.fuzzy_find("coca");
        assert!(matches.contains(&"Coca-Cola".to_string()));
    }

    #[test]
    fn test_fuzzy_find_no_match_returns_empty() {
        let mut dict = CategoryDict::new();
        let cat = dict.create_category("Drikke", "#FF0000");
        dict.assign_product_to_category("Cola", cat.id);
        let matches = dict.fuzzy_find("xyz123");
        assert!(matches.is_empty());
    }

    #[test]
    fn test_list_all_returns_all_categories() {
        let mut dict = CategoryDict::new();
        dict.create_category("Drikke", "#FF0000");
        dict.create_category("Snacks", "#00FF00");
        assert_eq!(dict.list_all().len(), 2);
    }

    #[test]
    fn test_set_color_changes_color() {
        let mut dict = CategoryDict::new();
        let cat = dict.create_category("Drikke", "#FF0000");
        dict.set_color(cat.id, "#0000FF");
        assert_eq!(dict.list_all()[0].color, "#0000FF");
    }

    #[test]
    fn test_rename_product_moves_mapping() {
        let mut dict = CategoryDict::new();
        let cat = dict.create_category("Drikke", "#FF0000");
        dict.assign_product_to_category("Cola", cat.id);
        dict.rename_product("Cola", "Cola Zero");
        assert!(dict.get_product_category("Cola").is_none());
        assert_eq!(dict.get_product_category("Cola Zero").unwrap().id, cat.id);
    }

    #[test]
    fn test_unassign_product_removes_mapping() {
        let mut dict = CategoryDict::new();
        let cat = dict.create_category("Drikke", "#FF0000");
        dict.assign_product_to_category("Cola", cat.id);
        dict.unassign_product("Cola");
        assert!(dict.get_product_category("Cola").is_none());
    }

    #[test]
    fn test_is_valid_color_accepts_hex() {
        assert!(is_valid_color("#FF0000"));
        assert!(is_valid_color("#3b82f6"));
        assert!(is_valid_color("#a4d007"));
    }

    #[test]
    fn test_is_valid_color_rejects_invalid() {
        assert!(!is_valid_color("FF0000"), "missing #");
        assert!(!is_valid_color("#FF00"), "too short");
        assert!(!is_valid_color("#FF000"), "too short");
        assert!(!is_valid_color("#FF00000"), "too long");
        assert!(!is_valid_color("#GG0000"), "not hex");
        assert!(!is_valid_color(""), "empty");
    }
}
