---
title: "NSUserAutomatorTask.CompletionHandler"
path: /documentation/foundation/nsuserautomatortask/completionhandler
url: https://developer.apple.com/documentation/foundation/nsuserautomatortask/completionhandler
kind: typealias
module: Foundation
platforms: "macOS 10.0+"
---

# NSUserAutomatorTask.CompletionHandler

*Type Alias*

Implement this block to retrieve the output of the Automator workflow executed by [`execute(withInput:completionHandler:)`](execute(withinput_completionhandler_)~927a33.md).

**Availability:** macOS 10.0+

```swift
typealias CompletionHandler = @Sendable (Any?, (any Error)?) -> Void
```
