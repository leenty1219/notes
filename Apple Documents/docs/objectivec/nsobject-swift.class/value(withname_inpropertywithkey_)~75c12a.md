---
title: "value(withName:inPropertyWithKey:)"
path: /documentation/objectivec/nsobject-swift.class/value(withname:inpropertywithkey:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/value(withname:inpropertywithkey:)
kind: method
module: Objective-C Runtime
platforms: "Mac Catalyst, macOS"
---

# value(withName:inPropertyWithKey:)

*Instance Method*

Retrieves a named object from the collection specified by the passed key.

**Availability:** Mac Catalyst, macOS

```swift
func value(withName name: String, inPropertyWithKey key: String) -> Any?
```

## Discussion

The method `valueIn<Key>WithName:` is used if it exists. Otherwise, raises an `NSUndefinedKeyException`.

## See Also

### Access by name, key, or ID

- [`insertValue(_:inPropertyWithKey:)`](insertvalue(__inpropertywithkey_)~3c2806.md) — Inserts an object in the collection specified by the passed key.
- [`value(withUniqueID:inPropertyWithKey:)`](value(withuniqueid_inpropertywithkey_)~fcd149.md) — Retrieves an object by ID from the collection specified by the passed key.
