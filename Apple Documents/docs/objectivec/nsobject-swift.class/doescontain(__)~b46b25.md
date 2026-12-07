---
title: "doesContain(_:)"
path: /documentation/objectivec/nsobject-swift.class/doescontain(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/doescontain(_:)
kind: method
module: Objective-C Runtime
platforms: "Mac Catalyst, macOS"
---

# doesContain(_:)

*Instance Method*

Returns a Boolean value that indicates whether the receiver contains a given object.

**Availability:** Mac Catalyst, macOS

```swift
func doesContain(_ object: Any) -> Bool
```

## Parameters

- `object`: The object to search for in the receiver.

## Return Value

[`YES`](../yes.md) if the receiver contains `object`, otherwise [`NO`](../no.md).

## Discussion

Currently, [`doesContain(_:)`](doescontain(__)~b46b25.md) messages are never sent to any object from within Cocoa itself.

The default implementation for this method provided by `NSObject` returns [`YES`](../yes.md) if the receiver is actually an `NSArray` object and an [`indexOfObjectIdentical(to:)`](../../foundation/nsarray/indexofobjectidentical(to_)~81a094.md) message sent to the same object would return something other than `NSNotFound`.
