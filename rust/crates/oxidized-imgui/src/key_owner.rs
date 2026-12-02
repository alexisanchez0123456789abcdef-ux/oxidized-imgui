//! Key ownership: who is allowed to read a key.
//!
//! `ImGuiContext::KeysOwnerData` is one record per named key saying who owns it, whether the owner is
//! locked away from everybody else for this frame or until the key comes up, and what the next frame
//! will see. `SetKeyOwner` claims a key, `TestKeyOwner` asks whether the caller may read it, and
//! `SetItemKeyOwner` does the common "the item under the mouse owns this key" pattern.
//!
//! What it is for: a widget that reacts to a key on hover (say a list that scrolls with the wheel, or a
//! button bound to a shortcut) has to take that key away from everything else, or one press would
//! trigger two things.
//!
//! What it does not cover: the reference's routing table (`ImGuiKeyRoutingTable`, the per-chord
//! priority queue `Shortcut` uses to decide which of several callers gets a chord) is a separate
//! mechanism and is not modelled here. Ownership is the part that decides whether a key may be read at
//! all, and it is what `SetItemKeyOwner` promises.

use crate::id::ImGuiID;
use crate::io::{Key, KeyData};

/// `ImGuiKeyOwner_Any`: the caller does not test a specific owner, so any owner that did not lock the
/// key is accepted. It is zero, which is also what "no owner id passed" means in the reference.
pub const ANY_OWNER: ImGuiID = 0;

/// `ImGuiKeyOwner_NoOwner`: the key has no owner, and no owner may be recorded for it.
pub const NO_OWNER: ImGuiID = u32::MAX;

/// `ImGuiInputFlags_LockThisFrame`: only the owner may read the key until the frame ends.
pub const LOCK_THIS_FRAME: u32 = 1 << 20;
/// `ImGuiInputFlags_LockUntilRelease`: the same, and it lasts until the key comes up.
pub const LOCK_UNTIL_RELEASE: u32 = 1 << 21;
/// `ImGuiInputFlags_CondHovered`: `SetItemKeyOwner` claims the key only while the item is hovered.
pub const COND_HOVERED: u32 = 1 << 22;
/// `ImGuiInputFlags_CondActive`: and only while the item is active.
pub const COND_ACTIVE: u32 = 1 << 23;
/// `ImGuiInputFlags_CondDefault_`: both conditions, which is what `SetItemKeyOwner(key)` means.
pub const COND_DEFAULT: u32 = COND_HOVERED | COND_ACTIVE;

/// `ImGuiKeyOwnerData`: the ownership of one key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyOwner {
    /// `OwnerCurr`: who owns the key right now.
    pub curr: ImGuiID,
    /// `OwnerNext`: who will own it on the next frame, which is where a claim made this frame lives.
    pub next: ImGuiID,
    /// `LockThisFrame`: reading the key requires the explicit owner, `ANY_OWNER` included.
    pub lock_this_frame: bool,
    /// `LockUntilRelease`: the same, kept until the key comes up.
    pub lock_until_release: bool,
}

impl Default for KeyOwner {
    fn default() -> Self {
        Self {
            curr: NO_OWNER,
            next: NO_OWNER,
            lock_this_frame: false,
            lock_until_release: false,
        }
    }
}

impl KeyOwner {
    /// `SetKeyOwner`: claim the key for `owner_id`, with the lock flags that came with the claim.
    pub fn set(&mut self, owner_id: ImGuiID, flags: u32) {
        self.curr = owner_id;
        self.next = owner_id;
        // A claim cannot lock by default: that would break every caller that reads keys without an
        // owner, which is what the whole legacy API does.
        self.lock_until_release = flags & LOCK_UNTIL_RELEASE != 0;
        self.lock_this_frame = flags & LOCK_THIS_FRAME != 0 || self.lock_until_release;
    }

    /// `TestKeyOwner`: may `owner_id` read this key?
    ///
    /// `ANY_OWNER` is refused only when the key is locked; a specific owner is refused when somebody
    /// else owns the key or when the lock is on.
    ///
    /// What it does not cover: the reference also refuses every keyboard key to a caller that is not
    /// the active id while `ActiveIdUsingAllKeyboardKeys` is set, which belongs to the navigation
    /// system the crate does not have.
    pub fn test(&self, owner_id: ImGuiID) -> bool {
        if owner_id == ANY_OWNER {
            return !self.lock_this_frame;
        }
        if self.curr != owner_id {
            if self.lock_this_frame {
                return false;
            }
            if self.curr != NO_OWNER {
                return false;
            }
        }
        true
    }
}

/// `UpdateKeyboardInputs`: what the next frame sees becomes the current one, an owner of a key that is
/// not down is dropped, and the till-release lock dies with the key.
///
/// The order matters for the answer `TestKeyOwner` gives on the frame of a release: ownership is
/// released on the frame *after* the release, so a click that opens a window and then releases still
/// has its owner while the release is being handled.
pub fn promote(owners: &mut [KeyOwner; Key::COUNT], keys: &[KeyData; Key::COUNT]) {
    for (owner, data) in owners.iter_mut().zip(keys.iter()) {
        owner.curr = owner.next;
        if !data.down {
            owner.next = NO_OWNER;
        }
        // `LockThisFrame = LockUntilRelease = LockUntilRelease && Down`: both flags take the same
        // value, so a lock that lasts until the release dies *with* the frame lock on the frame the
        // key comes up, not one frame later.
        let locked = owner.lock_until_release && data.down;
        owner.lock_this_frame = locked;
        owner.lock_until_release = locked;
    }
}

impl crate::context::Context {
    /// `ImGuiContext::KeysOwnerData` for one key.
    pub fn key_owner(&self, key: Key) -> &KeyOwner {
        &self.key_owners[key.index()]
    }

    /// `GetKeyOwner`: who owns the key right now, or `NO_OWNER`.
    pub fn get_key_owner(&self, key: Key) -> ImGuiID {
        self.key_owner(key).curr
    }

    /// `SetKeyOwner`: claim a key, with the lock and condition flags of the extended version.
    ///
    /// What it does not cover: the reference asserts on illegal combinations (claiming with
    /// `ANY_OWNER` and no lock, flags that this function does not support) because they can only come
    /// from a bug in the caller; this takes them and does nothing surprising with them.
    pub fn set_key_owner(&mut self, key: Key, owner_id: ImGuiID, flags: u32) {
        self.key_owner_mut(key).set(owner_id, flags);
    }

    /// `TestKeyOwner`: may `owner_id` read the key?
    pub fn test_key_owner(&self, key: Key, owner_id: ImGuiID) -> bool {
        self.key_owner(key).test(owner_id)
    }

    /// The whole table, for the chord check that only has the key identifier.
    pub(crate) fn key_owners(&self) -> &[KeyOwner] {
        &self.key_owners
    }

    /// The mutable record, for the claim path.
    fn key_owner_mut(&mut self, key: Key) -> &mut KeyOwner {
        &mut self.key_owners[key.index()]
    }

    /// `IsKeyPressed(key, repeat_flags, owner_id)`: the internal overload with an explicit owner.
    ///
    /// It is the reference's composition: the key went down this frame *and* the owner passes
    /// `TestKeyOwner`. What it does not cover: the repeat flags, which need the per key repeat table.
    pub fn is_key_pressed_with_owner(&self, key: Key, owner_id: ImGuiID) -> bool {
        self.io().is_key_pressed(key) && self.test_key_owner(key, owner_id)
    }

    /// `SetItemKeyOwner`: the item submitted last claims the key while it is hovered or active.
    ///
    /// It returns whether the ownership was taken, which is the shortcut the reference documents for
    /// `if (TestKeyOwner(key) && (IsItemHovered() || IsItemActive())) SetKeyOwner(key, GetItemID())`.
    ///
    /// What it does not cover: a key the crate does not model is refused instead of asserted on.
    pub fn set_item_key_owner(&mut self, key_id: u32) -> bool {
        let Some(key) = Key::from_id(key_id) else {
            return false;
        };
        let id = self.last_item_id();
        if id == 0 {
            return false;
        }
        let flags = COND_DEFAULT;
        let hovered = self.hovered_id() == Some(id);
        let active = self.active_id() == Some(id);
        if !((hovered && flags & COND_HOVERED != 0) || (active && flags & COND_ACTIVE != 0)) {
            return false;
        }
        if !self.test_key_owner(key, id) {
            return false;
        }
        self.set_key_owner(key, id, 0);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn owner_of(id: ImGuiID) -> KeyOwner {
        let mut owner = KeyOwner::default();
        owner.set(id, 0);
        owner
    }

    /// The owner the claim names may read the key; anybody else may not, and a key nobody owns is
    /// readable by everyone.
    #[test]
    fn an_owned_key_is_only_readable_by_its_owner() {
        let owner = owner_of(7);
        assert!(owner.test(7));
        assert!(!owner.test(9));
        // `ANY_OWNER` accepts a claimed key as long as it is not locked.
        assert!(owner.test(ANY_OWNER));
        assert!(KeyOwner::default().test(9));
    }

    /// A lock refuses everybody but the owner, `ANY_OWNER` included, and the till-release lock keeps
    /// the frame lock on as well.
    #[test]
    fn a_lock_refuses_everybody_but_the_owner() {
        let mut owner = KeyOwner::default();
        owner.set(7, LOCK_THIS_FRAME);
        assert!(owner.test(7));
        assert!(!owner.test(ANY_OWNER));
        assert!(!owner.lock_until_release);

        let mut owner = KeyOwner::default();
        owner.set(7, LOCK_UNTIL_RELEASE);
        assert!(owner.test(7));
        assert!(owner.lock_this_frame && owner.lock_until_release);
    }

    /// The promotion drops the owner of a key that is up, and a release takes the till-release lock
    /// with it. The release frame still sees the old owner.
    #[test]
    fn the_promotion_reads_what_the_next_frame_sees() {
        let mut owners = [KeyOwner::default(); Key::COUNT];
        let mut keys = [KeyData::default(); Key::COUNT];
        let index = Key::S.index();
        owners[index].set(7, LOCK_UNTIL_RELEASE);
        keys[index].down = true;
        // The key is held: the claim carries over untouched.
        promote(&mut owners, &keys);
        assert_eq!(owners[index].curr, 7);
        assert!(owners[index].lock_this_frame);
        // The key comes up: this frame still owns it, the next one does not, and the lock is gone.
        keys[index].down = false;
        promote(&mut owners, &keys);
        assert_eq!(owners[index].curr, 7);
        assert!(!owners[index].lock_this_frame && !owners[index].lock_until_release);
        assert_eq!(owners[index].next, NO_OWNER);
        // And now nobody owns it.
        promote(&mut owners, &keys);
        assert_eq!(owners[index].curr, NO_OWNER);
    }
}
