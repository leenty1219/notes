---
title: "propagatesDeletesAtEndOfEvent"
path: /documentation/coredata/nsmanagedobjectcontext/propagatesdeletesatendofevent
url: https://developer.apple.com/documentation/coredata/nsmanagedobjectcontext/propagatesdeletesatendofevent
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# propagatesDeletesAtEndOfEvent

*Instance Property*

A Boolean value that indicates whether the context propagates deletes at the end of the event in which a change was made.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var propagatesDeletesAtEndOfEvent: Bool { get set }
```

## Discussion

[`true`](../../swift/true.md) if the receiver propagates deletes at the end of the event in which a change was made, [`false`](../../swift/false.md) if it propagates deletes only during a save operation. The default is [`true`](../../swift/true.md).
