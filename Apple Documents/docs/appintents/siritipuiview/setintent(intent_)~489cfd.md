---
title: "setIntent(intent:)"
path: /documentation/appintents/siritipuiview/setintent(intent:)
url: https://developer.apple.com/documentation/appintents/siritipuiview/setintent(intent:)
kind: method
module: AppIntents
platforms: "iOS 16.0+, iPadOS 16.0+, visionOS"
---

# setIntent(intent:)

*Instance Method*

Sets an `AppIntent` for this view. This must be called before presenting the view.

**Availability:** iOS 16.0+, iPadOS 16.0+, visionOS

```swift
@MainActor @preconcurrency final func setIntent<Intent>(intent: Intent) where Intent : AppIntent
```

## Discussion

The provided `AppIntent` must be a valid App Shortcut for this view to work correctly.
