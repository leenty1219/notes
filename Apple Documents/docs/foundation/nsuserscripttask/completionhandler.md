---
title: "NSUserScriptTask.CompletionHandler"
path: /documentation/foundation/nsuserscripttask/completionhandler
url: https://developer.apple.com/documentation/foundation/nsuserscripttask/completionhandler
kind: typealias
module: Foundation
platforms: "macOS 10.0+"
---

# NSUserScriptTask.CompletionHandler

*Type Alias*

Implement this block to retrieve the error of the script executed by [`execute(completionHandler:)`](execute(completionhandler_)~a722d1.md).

**Availability:** macOS 10.0+

```swift
typealias CompletionHandler = @Sendable ((any Error)?) -> Void
```
