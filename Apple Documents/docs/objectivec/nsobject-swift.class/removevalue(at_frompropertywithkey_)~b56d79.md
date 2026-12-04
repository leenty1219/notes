---
title: "removeValue(at:fromPropertyWithKey:)"
path: /documentation/objectivec/nsobject-swift.class/removevalue(at:frompropertywithkey:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/removevalue(at:frompropertywithkey:)
kind: method
module: Objective-C Runtime
platforms: "Mac Catalyst, macOS"
---

# removeValue(at:fromPropertyWithKey:)

*Instance Method*

Removes the object at the specified index from the collection specified by the passed key.

**Availability:** Mac Catalyst, macOS

```swift
func removeValue(at index: Int, fromPropertyWithKey key: String)
```

## Discussion

The method `removeFrom<Key>AtIndex:` is invoked if it exists. If no corresponding scripting-KVC-compliant method (`-removeFrom<Key>AtIndex:`) is found, this method invokes `-mutableArrayValueForKey:` and mutates the result.

> **Note**
>
>  Prior to OS X version 10.4, this method did not invoke `-mutableArrayValueForKey:`.

## See Also

### Indexed access

- [`insertValue(_:at:inPropertyWithKey:)`](insertvalue(__at_inpropertywithkey_)~920275.md) — Inserts an object at the specified index in the collection specified by the passed key.
- [`replaceValue(at:inPropertyWithKey:withValue:)`](replacevalue(at_inpropertywithkey_withvalue_)~22dc04.md) — Replaces the object at the specified index in the collection specified by the passed key.
- [`value(at:inPropertyWithKey:)`](value(at_inpropertywithkey_)~71d6e6.md) — Retrieves an indexed object from the collection specified by the passed key.
