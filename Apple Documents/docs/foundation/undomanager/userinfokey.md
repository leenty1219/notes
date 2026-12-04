---
title: "UndoManager.UserInfoKey"
path: /documentation/foundation/undomanager/userinfokey
url: https://developer.apple.com/documentation/foundation/undomanager/userinfokey
kind: struct
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# UndoManager.UserInfoKey

*Structure*

An extensible namespace for undo and redo user info keys.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
struct UserInfoKey
```

## Discussion

Extend this type with the names of user info keys you want to associate with undo actions, like this:

```swift
extension UndoManager.UserInfoKey {
    static let icon: UndoManager.UserInfoKey = "icon"
}
```

You then use this key when you set and get undo user info values.

```swift
self.undoManager.setActionUserInfoValue(Image(named: "new_layer"), forKey: .icon)

```

## Topics

### Creating a user info key from a raw value

- [`init(_:)`](userinfokey/init(__)~00a2b9.md) — Creates a user info key from the given string.
- [`init(rawValue:)`](userinfokey/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Working with user info

- [`setActionUserInfoValue(_:forKey:)`](setactionuserinfovalue(__forkey_)~ceb6ba.md) — Sets a user info value for an undo or redo action.
- [`undoActionUserInfoValue(forKey:)`](undoactionuserinfovalue(forkey_)~0d5bc4.md) — Retrieves the undo action’s user info value for the given key.
- [`redoActionUserInfoValue(forKey:)`](redoactionuserinfovalue(forkey_)~e57b9a.md) — Retrieves the redo action’s user info value for the given key.
