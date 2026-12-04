---
title: "invalidate()"
path: /documentation/corenfc/cardsession/invalidate()
url: https://developer.apple.com/documentation/corenfc/cardsession/invalidate()
kind: method
module: Core NFC
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+"
---

# invalidate()

*Instance Method*

Invalidates the current card emulation session.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+

```swift
func invalidate()
```

## Discussion

This call stops any currently-running card emulation.

To restart, create a new [`CardSession`](../cardsession.md) instance with `startSession()`.
