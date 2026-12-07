---
title: "value(at:inPropertyWithKey:)"
path: /documentation/objectivec/nsobject-swift.class/value(at:inpropertywithkey:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/value(at:inpropertywithkey:)
kind: method
module: Objective-C Runtime
platforms: "Mac Catalyst, macOS"
---

# value(at:inPropertyWithKey:)

*Instance Method*

Retrieves an indexed object from the collection specified by the passed key.

**Availability:** Mac Catalyst, macOS

```swift
func value(at index: Int, inPropertyWithKey key: String) -> Any?
```

## Discussion

This actually works with a single-value key as well if `index` is 0. The method `valueIn<Key>AtIndex:` is used if it exists.

## See Also

### Indexed access

- [`insertValue(_:at:inPropertyWithKey:)`](insertvalue(__at_inpropertywithkey_)~920275.md) — Inserts an object at the specified index in the collection specified by the passed key.
- [`removeValue(at:fromPropertyWithKey:)`](removevalue(at_frompropertywithkey_)~b56d79.md) — Removes the object at the specified index from the collection specified by the passed key.
- [`replaceValue(at:inPropertyWithKey:withValue:)`](replacevalue(at_inpropertywithkey_withvalue_)~22dc04.md) — Replaces the object at the specified index in the collection specified by the passed key.
