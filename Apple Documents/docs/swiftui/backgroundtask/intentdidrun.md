---
title: "intentDidRun"
path: /documentation/swiftui/backgroundtask/intentdidrun
url: https://developer.apple.com/documentation/swiftui/backgroundtask/intentdidrun
kind: property
module: SwiftUI
platforms: "watchOS 9.0+"
---

# intentDidRun

*Type Property*

A background task used to update your app after a SiriKit intent runs.

**Availability:** watchOS 9.0+

```swift
static var intentDidRun: BackgroundTask<Void, Void> { get }
```

## See Also

### Updating intents and shortcuts

- [`relevantShortcut`](relevantshortcut.md) — A background task used to periodically donate relevant Siri shortcuts.
