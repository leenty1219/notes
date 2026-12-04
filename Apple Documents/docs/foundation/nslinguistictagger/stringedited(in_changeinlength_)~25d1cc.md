---
title: "stringEdited(in:changeInLength:)"
path: /documentation/foundation/nslinguistictagger/stringedited(in:changeinlength:)
url: https://developer.apple.com/documentation/foundation/nslinguistictagger/stringedited(in:changeinlength:)
kind: method
module: Foundation
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# stringEdited(in:changeInLength:)

*Instance Method*

Notifies the linguistic tagger that the string (if mutable) has changed as specified by the parameters.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
func stringEdited(in newRange: NSRange, changeInLength delta: Int)
```

## Parameters

- `newRange`: The range in the final string that was edited.
- `delta`: The change in length.
