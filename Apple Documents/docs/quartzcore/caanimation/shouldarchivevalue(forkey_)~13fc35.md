---
title: "shouldArchiveValue(forKey:)"
path: /documentation/quartzcore/caanimation/shouldarchivevalue(forkey:)
url: https://developer.apple.com/documentation/quartzcore/caanimation/shouldarchivevalue(forkey:)
kind: method
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# shouldArchiveValue(forKey:)

*Instance Method*

Specifies whether the value of the property for a given key is archived.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func shouldArchiveValue(forKey key: String) -> Bool
```

## Parameters

- `key`: The name of one of the receiver’s properties.

## Return Value

[`true`](../../swift/true.md) if the specified property should be archived, otherwise [`false`](../../swift/false.md).

## Discussion

Called by the object’s implementation of `encodeWithCoder:`. The object must implement keyed archiving.

The default implementation returns [`true`](../../swift/true.md).

## See Also

### Related Documentation

- [Core Animation Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/CoreAnimation_guide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40004514)
