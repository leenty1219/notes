---
title: "isNotEqual(to:)"
path: /documentation/objectivec/nsobject-swift.class/isnotequal(to:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/isnotequal(to:)
kind: method
module: Objective-C Runtime
platforms: "Mac Catalyst, macOS"
---

# isNotEqual(to:)

*Instance Method*

Returns a Boolean value that indicates whether the receiver is not equal to another given object.

**Availability:** Mac Catalyst, macOS

```swift
func isNotEqual(to object: Any?) -> Bool
```

## Parameters

- `object`: The object with which to compare the receiver.

## Return Value

[`YES`](../yes.md) if the receiver is not equal to `object`, otherwise [`NO`](../no.md).

## Discussion

Currently, [`isNotEqual(to:)`](isnotequal(to_)~ba61be.md) messages are never sent to any object from within Cocoa itself.

The default implementation for this method provided by `NSObject` method returns [`YES`](../yes.md) if an `isEqual:` message sent to the same object would return [`NO`](../no.md).
