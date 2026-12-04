---
title: "insertValue(_:at:inPropertyWithKey:)"
path: /documentation/objectivec/nsobject-swift.class/insertvalue(_:at:inpropertywithkey:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/insertvalue(_:at:inpropertywithkey:)
kind: method
module: Objective-C Runtime
platforms: "Mac Catalyst, macOS"
---

# insertValue(_:at:inPropertyWithKey:)

*Instance Method*

Inserts an object at the specified index in the collection specified by the passed key.

**Availability:** Mac Catalyst, macOS

```swift
func insertValue(_ value: Any, at index: Int, inPropertyWithKey key: String)
```

## Discussion

The method `insertIn<Key>:atIndex:` is invoked if it exists. If no corresponding scripting-KVC-compliant method (`insertIn<Key>:atIndex:` ) is found, this method invokes `mutableArrayValueForKey:` and mutates the result.

> **Note**
>
>  Prior to OS X version 10.4, this method did not invoke `-mutableArrayValueForKey:`.

## See Also

### Indexed access

- [`removeValue(at:fromPropertyWithKey:)`](removevalue(at_frompropertywithkey_)~b56d79.md) — Removes the object at the specified index from the collection specified by the passed key.
- [`replaceValue(at:inPropertyWithKey:withValue:)`](replacevalue(at_inpropertywithkey_withvalue_)~22dc04.md) — Replaces the object at the specified index in the collection specified by the passed key.
- [`value(at:inPropertyWithKey:)`](value(at_inpropertywithkey_)~71d6e6.md) — Retrieves an indexed object from the collection specified by the passed key.
