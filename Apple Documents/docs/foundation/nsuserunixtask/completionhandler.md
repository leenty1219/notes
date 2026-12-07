---
title: "NSUserUnixTask.CompletionHandler"
path: /documentation/foundation/nsuserunixtask/completionhandler
url: https://developer.apple.com/documentation/foundation/nsuserunixtask/completionhandler
kind: typealias
module: Foundation
platforms: "macOS 10.0+"
---

# NSUserUnixTask.CompletionHandler

*Type Alias*

Implement this block to retrieve an error from the Unix scripted executed by [`execute(withArguments:completionHandler:)`](execute(witharguments_completionhandler_)~5136a2.md).

**Availability:** macOS 10.0+

```swift
typealias CompletionHandler = @Sendable ((any Error)?) -> Void
```
