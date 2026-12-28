// Source of truth: v3/docs/testsuite.md > kernel::users
use rust_decimal::Decimal;

#[derive(Debug, Clone, PartialEq)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub balance: Decimal, // negative = owes money (debetbok)
    pub active: bool,
    pub created_at: i64,
}

impl User {
    pub fn new(id: i64, username: String, email: String) -> Self {
        Self {
            id,
            username,
            email,
            balance: Decimal::ZERO,
            active: true,
            created_at: 0,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct UserList {
    users: Vec<User>,
    next_id: i64,
}

impl UserList {
    pub fn new() -> Self {
        Self {
            users: Vec::new(),
            next_id: 1,
        }
    }

    /// Add a new user, returns a reference to the created user.
    pub fn add(&mut self, username: &str, email: &str) -> &User {
        let user = User::new(self.next_id, username.to_string(), email.to_string());
        self.next_id += 1;
        self.users.push(user);
        self.users.last().unwrap()
    }

    /// Find a user by exact username match.
    pub fn find(&self, username: &str) -> Option<&User> {
        self.users.iter().find(|u| u.username == username)
    }

    /// Find a user by case-insensitive username match.
    pub fn find_case_insensitive(&self, username: &str) -> Option<&User> {
        self.users
            .iter()
            .find(|u| u.username.eq_ignore_ascii_case(username))
    }

    /// Find a user by id.
    pub fn find_by_id(&self, user_id: i64) -> Option<&User> {
        self.users.iter().find(|u| u.id == user_id)
    }

    /// All users, in insertion order (admin user list).
    pub fn list_all(&self) -> &[User] {
        &self.users
    }

    /// Update username and email. Returns false if another user already has
    /// that username (case-insensitive) — the caller shows an error.
    pub fn update(&mut self, user_id: i64, username: &str, email: &str) -> bool {
        if self
            .users
            .iter()
            .any(|u| u.id != user_id && u.username.eq_ignore_ascii_case(username))
        {
            return false;
        }
        if let Some(user) = self.users.iter_mut().find(|u| u.id == user_id) {
            user.username = username.to_string();
            user.email = email.to_string();
            true
        } else {
            false
        }
    }

    /// Deactivate a user. No-op if user not found (defensive against stale ids).
    pub fn deactivate(&mut self, user_id: i64) {
        if let Some(user) = self.users.iter_mut().find(|u| u.id == user_id) {
            user.active = false;
        }
    }

    /// Re-activate a previously deactivated user. No-op if not found.
    pub fn activate(&mut self, user_id: i64) {
        if let Some(user) = self.users.iter_mut().find(|u| u.id == user_id) {
            user.active = true;
        }
    }

    /// Adjust a user's balance by `delta`. Panics if user not found — the caller
    /// must have already verified the user exists.
    pub fn adjust_balance(&mut self, user_id: i64, delta: Decimal, _reason: &str) {
        let user = self
            .users
            .iter_mut()
            .find(|u| u.id == user_id)
            .unwrap_or_else(|| panic!("user {user_id} not found"));
        user.balance += delta;
    }

    /// Find active users whose username starts with query (case-insensitive).
    /// Used for login autocomplete.
    pub fn search_prefix(&self, query: &str, limit: usize) -> Vec<&User> {
        if query.is_empty() {
            return Vec::new();
        }
        let q = query.to_lowercase();
        self.users
            .iter()
            .filter(|u| u.active && u.username.to_lowercase().starts_with(&q))
            .take(limit)
            .collect()
    }

    /// Sum of all users' balances (positive + negative).
    pub fn get_total_balance(&self) -> Decimal {
        self.users.iter().map(|u| u.balance).sum()
    }

    /// Sum of negative balances only. Returns a negative Decimal (or zero if no debt).
    pub fn get_total_debt(&self) -> Decimal {
        self.users
            .iter()
            .filter(|u| u.balance < Decimal::ZERO)
            .map(|u| u.balance)
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;

    #[test]
    fn test_add_user() {
        let mut list = UserList::new();
        let user = list.add("ola", "ola@example.com");
        assert_eq!(user.username, "ola");
        assert_eq!(user.email, "ola@example.com");
    }

    #[test]
    fn test_find_user_by_name() {
        let mut list = UserList::new();
        list.add("ola", "ola@example.com");
        let found = list.find("ola");
        assert!(found.is_some());
        assert_eq!(found.unwrap().username, "ola");
    }

    #[test]
    fn test_find_user_case_insensitive() {
        let mut list = UserList::new();
        list.add("Ola", "ola@example.com");
        let found = list.find_case_insensitive("ola");
        assert!(found.is_some());
    }

    #[test]
    fn test_find_nonexistent_user_returns_none() {
        let list = UserList::new();
        assert!(list.find("nobody").is_none());
    }

    #[test]
    fn test_deactivate_user_preserves_sales_history() {
        // Spec: deactivating should not remove the user, just mark inactive.
        // Sales history references users — they must persist.
        let mut list = UserList::new();
        let user = list.add("ola", "ola@example.com");
        let id = user.id;
        list.deactivate(id);
        let found = list.find("ola");
        assert!(found.is_some(), "deactivated user must still exist");
        assert!(!found.unwrap().active, "user should be marked inactive");
    }

    #[test]
    #[ignore = "requires auth layer"]
    fn test_deactivated_user_cannot_login() {
        // Will be tested at HTTP layer once auth exists
    }

    #[test]
    fn test_adjust_balance_positive() {
        let mut list = UserList::new();
        let user = list.add("ola", "ola@example.com");
        let id = user.id;
        list.adjust_balance(id, dec!(100.00), "innskudd");
        let found = list.find("ola").unwrap();
        assert_eq!(found.balance, dec!(100.00));
    }

    #[test]
    fn test_adjust_balance_negative() {
        let mut list = UserList::new();
        let user = list.add("ola", "ola@example.com");
        let id = user.id;
        list.adjust_balance(id, dec!(-50.00), "kjøp");
        let found = list.find("ola").unwrap();
        assert_eq!(found.balance, dec!(-50.00));
    }

    #[test]
    fn test_get_total_balance() {
        let mut list = UserList::new();
        let u1 = list.add("ola", "");
        let id1 = u1.id;
        list.adjust_balance(id1, dec!(100.00), "innskudd");
        let u2 = list.add("kari", "");
        let id2 = u2.id;
        list.adjust_balance(id2, dec!(50.00), "innskudd");
        assert_eq!(list.get_total_balance(), dec!(150.00));
    }

    #[test]
    fn test_get_total_debt() {
        // Spec: total debt = sum of negative balances only
        let mut list = UserList::new();
        let u1 = list.add("ola", "");
        let id1 = u1.id;
        list.adjust_balance(id1, dec!(-30.00), "kjøp");
        let u2 = list.add("kari", "");
        let id2 = u2.id;
        list.adjust_balance(id2, dec!(50.00), "innskudd");
        assert_eq!(list.get_total_debt(), dec!(-30.00));
    }

    #[test]
    fn test_list_all_returns_all_users() {
        let mut list = UserList::new();
        list.add("ola", "");
        list.add("kari", "");
        assert_eq!(list.list_all().len(), 2);
    }

    #[test]
    fn test_update_user_changes_username_and_email() {
        let mut list = UserList::new();
        let user = list.add("ola", "old@example.com");
        let id = user.id;
        assert!(list.update(id, "ola2", "new@example.com"));
        let found = list.find("ola2").unwrap();
        assert_eq!(found.email, "new@example.com");
        assert!(list.find("ola").is_none());
    }

    #[test]
    fn test_update_user_duplicate_username_rejected() {
        let mut list = UserList::new();
        let u1 = list.add("ola", "");
        let id1 = u1.id;
        list.add("kari", "");
        assert!(!list.update(id1, "KARI", ""), "duplicate username (case-insensitive) must be rejected");
        assert_eq!(list.find_by_id(id1).unwrap().username, "ola");
    }

    #[test]
    fn test_activate_user_reactivates() {
        let mut list = UserList::new();
        let user = list.add("ola", "");
        let id = user.id;
        list.deactivate(id);
        list.activate(id);
        assert!(list.find_by_id(id).unwrap().active);
    }
}
