---
title: "appleEvent"
path: /documentation/foundation/nsscriptcommand/appleevent
url: https://developer.apple.com/documentation/foundation/nsscriptcommand/appleevent
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# appleEvent

*Instance Property*

If the receiver was constructed by Cocoa scripting’s built-in Apple event handling, returns the Apple event descriptor from which it was constructed.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
@NSCopying var appleEvent: NSAppleEventDescriptor? { get }
```

## Discussion

The effects of mutating or retaining this descriptor are undefined, although it may be copied.
