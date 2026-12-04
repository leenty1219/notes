---
title: "unarchiverWillFinish(_:)"
path: /documentation/foundation/nskeyedunarchiverdelegate/unarchiverwillfinish(_:)
url: https://developer.apple.com/documentation/foundation/nskeyedunarchiverdelegate/unarchiverwillfinish(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# unarchiverWillFinish(_:)

*Instance Method*

Notifies the delegate that decoding is about to finish.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func unarchiverWillFinish(_ unarchiver: NSKeyedUnarchiver)
```

## Parameters

- `unarchiver`: An unarchiver for which the receiver is the delegate.

## See Also

### Finishing Decoding

- [`unarchiverDidFinish(_:)`](unarchiverdidfinish(__)~771064.md) — Notifies the delegate that decoding has finished.
