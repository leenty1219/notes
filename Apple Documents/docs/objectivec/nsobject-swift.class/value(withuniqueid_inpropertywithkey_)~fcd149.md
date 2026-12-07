---
title: "value(withUniqueID:inPropertyWithKey:)"
path: /documentation/objectivec/nsobject-swift.class/value(withuniqueid:inpropertywithkey:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/value(withuniqueid:inpropertywithkey:)
kind: method
module: Objective-C Runtime
platforms: "Mac Catalyst, macOS"
---

# value(withUniqueID:inPropertyWithKey:)

*Instance Method*

Retrieves an object by ID from the collection specified by the passed key.

**Availability:** Mac Catalyst, macOS

```swift
func value(withUniqueID uniqueID: Any, inPropertyWithKey key: String) -> Any?
```

## Discussion

The method `valueIn<Key>WithUniqueID:` is invoked if it exists. Otherwise, raises an `NSUndefinedKeyException`. The declared type of `uniqueID` in the constructed method must be `id`, `NSNumber *`, `NSString *`, or one of the scalar types that can be encapsulated by `NSNumber`.

## See Also

### Access by name, key, or ID

- [`insertValue(_:inPropertyWithKey:)`](insertvalue(__inpropertywithkey_)~3c2806.md) — Inserts an object in the collection specified by the passed key.
- [`value(withName:inPropertyWithKey:)`](value(withname_inpropertywithkey_)~75c12a.md) — Retrieves a named object from the collection specified by the passed key.
