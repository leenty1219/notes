---
title: "isPresented"
path: /documentation/appintents/siritipuiview/ispresented
url: https://developer.apple.com/documentation/appintents/siritipuiview/ispresented
kind: property
module: AppIntents
platforms: "iOS 16.0+, iPadOS 16.0+, visionOS"
---

# isPresented

*Instance Property*

Determines if the view should be presented to the user.

**Availability:** iOS 16.0+, iPadOS 16.0+, visionOS

```swift
@MainActor @objc @preconcurrency dynamic final var isPresented: Bool { get set }
```

## Discussion

Defaults to `true` and gets set to `false` after the dismissal button is tapped. Changing this has no affect if `allowsDismissal` is set to `false`. This value is KVO compliant.

## See Also

### Getting the view’s configuration

- [`allowsDismissal`](allowsdismissal.md) — Indicates if the tip view should display a dismissal button
