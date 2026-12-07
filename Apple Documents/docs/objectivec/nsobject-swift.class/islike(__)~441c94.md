---
title: "isLike(_:)"
path: /documentation/objectivec/nsobject-swift.class/islike(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/islike(_:)
kind: method
module: Objective-C Runtime
platforms: "Mac Catalyst, macOS"
---

# isLike(_:)

*Instance Method*

Returns a Boolean value that indicates whether the receiver is “like” another given object.

**Availability:** Mac Catalyst, macOS

```swift
func isLike(_ object: String) -> Bool
```

## Parameters

- `object`: The object with which to compare the receiver.

## Return Value

[`YES`](../yes.md) if the receiver is considered to be “like” `object`, otherwise [`NO`](../no.md).

## Discussion

Currently, [`isLike(_:)`](islike(__)~441c94.md) messages are never sent to any object from within Cocoa itself.

The default implementation for this method provided by `NSObject` method returns [`NO`](../no.md). `NSString` also provides an implementation of this method, which returns [`YES`](../yes.md) if the receiver matches a pattern described by `object`.
