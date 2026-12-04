---
title: "NSUserAppleScriptTask.CompletionHandler"
path: /documentation/foundation/nsuserapplescripttask/completionhandler
url: https://developer.apple.com/documentation/foundation/nsuserapplescripttask/completionhandler
kind: typealias
module: Foundation
platforms: "macOS 10.0+"
---

# NSUserAppleScriptTask.CompletionHandler

*Type Alias*

Implement this block to retrieve the result of the AppleScript executed by [`execute(withAppleEvent:completionHandler:)`](execute(withappleevent_completionhandler_)~82ab41.md).

**Availability:** macOS 10.0+

```swift
typealias CompletionHandler = @Sendable (NSAppleEventDescriptor?, (any Error)?) -> Void
```
