---
title: "isCaseInsensitiveLike(_:)"
path: /documentation/objectivec/nsobject-swift.class/iscaseinsensitivelike(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/iscaseinsensitivelike(_:)
kind: method
module: Objective-C Runtime
platforms: "Mac Catalyst, macOS"
---

# isCaseInsensitiveLike(_:)

*Instance Method*

Returns a Boolean value that indicates whether receiver is considered to be “like” a given string when the case of characters in the receiver is ignored.

**Availability:** Mac Catalyst, macOS

```swift
func isCaseInsensitiveLike(_ object: String) -> Bool
```

## Parameters

- `object`: The string with which to compare the receiver.

## Return Value

[`YES`](../yes.md) if the receiver is considered to be “like” `aString` when the case of characters in the receiver is ignored, otherwise [`NO`](../no.md).

## Discussion

Currently, [`isCaseInsensitiveLike(_:)`](iscaseinsensitivelike(__)~b4bd35.md) messages are never sent to any object from within Cocoa itself.

The default implementation for this method provided by `NSObject` returns [`NO`](../no.md). `NSString` also provides an implementation of this method, which returns [`YES`](../yes.md) if the receiver matches a pattern described by `aString`, ignoring the case of the characters in the receiver.
