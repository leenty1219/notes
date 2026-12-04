---
title: "authorizationViewDidHide(_:)"
path: /documentation/objectivec/nsobject-swift.class/authorizationviewdidhide(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/authorizationviewdidhide(_:)
kind: method
module: Objective-C Runtime
platforms: "macOS 10.3+"
---

# authorizationViewDidHide(_:)

*Instance Method*

Sent to the delegate to indicate that the view’s visibility has changed.

**Availability:** macOS 10.3+

```swift
func authorizationViewDidHide(_ view: SFAuthorizationView!)
```

## Discussion

This delegate method, if present, is called whenever the [`isHidden`](../../appkit/nsview/ishidden.md) method is called to show or hide the view.
