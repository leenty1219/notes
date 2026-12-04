---
title: "current()"
path: /documentation/foundation/nsscriptcommand/current()
url: https://developer.apple.com/documentation/foundation/nsscriptcommand/current()
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# current()

*Type Method*

If a command is being executed in the current thread by Cocoa scripting’s built-in Apple event handling, return the command.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class func current() -> NSScriptCommand?
```

## Discussion

A command is being executed in the current thread by Cocoa scripting’s built-in Apple event handling if an instance of `NSScriptCommand` is handling an [`execute()`](execute().md) message at this instant as the result of the dispatch of an Apple event. Returns `nil` otherwise. [`scriptErrorNumber`](scripterrornumber.md) and [`scriptErrorString`](scripterrorstring.md) messages sent to the returned command object will affect the reply event sent to the sender of the event from which the command was constructed, if the sender has requested a reply.

A suspended command is not considered the current command. If a command is suspended and no other command is being executed in the current thread, [`current()`](current().md) returns `nil`.
