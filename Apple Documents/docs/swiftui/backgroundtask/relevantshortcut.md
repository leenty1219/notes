---
title: "relevantShortcut"
path: /documentation/swiftui/backgroundtask/relevantshortcut
url: https://developer.apple.com/documentation/swiftui/backgroundtask/relevantshortcut
kind: property
module: SwiftUI
platforms: "watchOS 9.0+"
---

# relevantShortcut

*Type Property*

A background task used to periodically donate relevant Siri shortcuts.

**Availability:** watchOS 9.0+

```swift
static var relevantShortcut: BackgroundTask<Void, Void> { get }
```

## See Also

### Updating intents and shortcuts

- [`intentDidRun`](intentdidrun.md) — A background task used to update your app after a SiriKit intent runs.
