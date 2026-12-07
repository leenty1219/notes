---
title: "insertValue(_:inPropertyWithKey:)"
path: /documentation/objectivec/nsobject-swift.class/insertvalue(_:inpropertywithkey:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/insertvalue(_:inpropertywithkey:)
kind: method
module: Objective-C Runtime
platforms: "Mac Catalyst, macOS"
---

# insertValue(_:inPropertyWithKey:)

*Instance Method*

Inserts an object in the collection specified by the passed key.

**Availability:** Mac Catalyst, macOS

```swift
func insertValue(_ value: Any, inPropertyWithKey key: String)
```

## Discussion

The method `insertIn<Key>:` is used if it exists. Otherwise, raises an `NSUndefinedKeyException`. This is part of Cocoa’s scripting support for inserting newly-created objects into containers without explicitly specifying a location.

## See Also

### Access by name, key, or ID

- [`value(withName:inPropertyWithKey:)`](value(withname_inpropertywithkey_)~75c12a.md) — Retrieves a named object from the collection specified by the passed key.
- [`value(withUniqueID:inPropertyWithKey:)`](value(withuniqueid_inpropertywithkey_)~fcd149.md) — Retrieves an object by ID from the collection specified by the passed key.
