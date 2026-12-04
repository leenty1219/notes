---
title: "shared"
path: /documentation/coretelephony/ctslicingmanager/shared
url: https://developer.apple.com/documentation/coretelephony/ctslicingmanager/shared
kind: property
module: Core Telephony
platforms: "iOS 26.3+, iPadOS 26.3+, Mac Catalyst 26.3+"
---

# shared

*Type Property*

A shared singleton instance for accessing network slicing functionality.

**Availability:** iOS 26.3+, iPadOS 26.3+, Mac Catalyst 26.3+

```swift
static let shared: CTSlicingManager
```

## Discussion

Use this shared instance to access all network slicing capabilities. The `CTSlicingManager` uses a singleton pattern to ensure consistent state management across your app.

```swift
let manager = CTSlicingManager.shared
```
