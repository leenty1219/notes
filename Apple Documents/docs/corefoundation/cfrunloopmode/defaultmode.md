---
title: "defaultMode"
path: /documentation/corefoundation/cfrunloopmode/defaultmode
url: https://developer.apple.com/documentation/corefoundation/cfrunloopmode/defaultmode
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# defaultMode

*Type Property*

Run loop mode that should be used when a thread is in its default, or idle, state, waiting for an event. This mode is used when the run loop is started with [`CFRunLoopRun()`](../cfrunlooprun().md).

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static let defaultMode: CFRunLoopMode!
```
