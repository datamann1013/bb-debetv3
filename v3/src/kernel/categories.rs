// Source of truth: v3/docs/testsuite.md > kernel::categories
use std::collections::HashMap;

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

    pub fn create_category(&mut self, name: &str, color: &str) -> Category {
        // Spec: creating a duplicate returns the existing one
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

    pub fn assign_product_to_category(&mut self, product_name: &str, category_id: i64) {
        self.product_to_category
            .insert(product_name.to_string(), category_id);
    }

    pub fn get_product_category(&self, product_name: &str) -> Option<&Category> {
        let cat_id = self.product_to_category.get(product_name)?;
        self.categories.iter().find(|c| c.id == *cat_id)
    }

    pub fn get_products_in_category(&self, category_id: i64) -> Vec<String> {
        self.product_to_category
            .iter()
            .filter(|(_, &cid)| cid == category_id)
            .map(|(name, _)| name.clone())
            .collect()
    }

    pub fn delete_category(&mut self, category: &Category) {
        todo!()
    }

    pub fn rename_category(&mut self, category_id: i64, new_name: &str) {
        todo!()
    }

    pub fn fuzzy_find(&self, product_name: &str) -> Vec<String> {
        todo!()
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
        let cat = dict.create_category("Drikke", "#FF0000");
        dict.assign_product_to_category("Cola", cat.id);
        dict.assign_product_to_category("Fanta", cat.id);
        dict.assign_product_to_category("Snickers", cat.id);
        let products = dict.get_products_in_category(cat.id);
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
}
