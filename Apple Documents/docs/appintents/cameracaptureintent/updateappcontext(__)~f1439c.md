---
title: "updateAppContext(_:)"
path: /documentation/appintents/cameracaptureintent/updateappcontext(_:)
url: https://developer.apple.com/documentation/appintents/cameracaptureintent/updateappcontext(_:)
kind: method
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+"
---

# updateAppContext(_:)

*Type Method*

Whenever the in-app context for this intent changes any process containing this intent can call this method to provide updated state to the system.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+

```swift
static func updateAppContext(_ newContext: Self.AppContext?) async throws
```

## Discussion

Note: The size of data `newContext` uses when encoded with JSONEncoder can not exceed 4kB
