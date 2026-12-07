---
title: "replaceValue(at:inPropertyWithKey:withValue:)"
path: /documentation/objectivec/nsobject-swift.class/replacevalue(at:inpropertywithkey:withvalue:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/replacevalue(at:inpropertywithkey:withvalue:)
kind: method
module: Objective-C Runtime
platforms: "Mac Catalyst, macOS"
---

# replaceValue(at:inPropertyWithKey:withValue:)

*Instance Method*

Replaces the object at the specified index in the collection specified by the passed key.

**Availability:** Mac Catalyst, macOS

```swift
func replaceValue(at index: Int, inPropertyWithKey key: String, withValue value: Any)
```

## Discussion

The method `replaceIn<Key>:atIndex:` is invoked if it exists. If no corresponding scripting-KVC-compliant method (`-replaceIn<Key>atIndex:`) is found, this method invokes `-mutableArrayValueForKey:` and mutates the result.

> **Note**
>
>  Prior to OS X version 10.4, this method did not invoke `-mutableArrayValueForKey:`.

## See Also

### Indexed access

- [`insertValue(_:at:inPropertyWithKey:)`](insertvalue(__at_inpropertywithkey_)~920275.md) — Inserts an object at the specified index in the collection specified by the passed key.
- [`removeValue(at:fromPropertyWithKey:)`](removevalue(at_frompropertywithkey_)~b56d79.md) — Removes the object at the specified index from the collection specified by the passed key.
- [`value(at:inPropertyWithKey:)`](value(at_inpropertywithkey_)~71d6e6.md) — Retrieves an indexed object from the collection specified by the passed key.
