---
title: "distantFuture"
path: /documentation/foundation/nsdate/distantfuture
url: https://developer.apple.com/documentation/foundation/nsdate/distantfuture
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# distantFuture

*Type Property*

A date object representing a date in the distant future.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var distantFuture: Date { get }
```

## Return Value

An [`NSDate`](../nsdate.md) object representing a date in the distant future (in terms of centuries).

## Discussion

You can pass this value when an [`NSDate`](../nsdate.md) object is required to have the date argument essentially ignored. For example, the [`NSWindow`](../../appkit/nswindow.md) method [`nextEvent(matching:until:inMode:dequeue:)`](../../appkit/nswindow/nextevent(matching_until_inmode_dequeue_)~0880e7.md) returns `nil` if an event specified in the event mask does not happen before the specified date. You can use the object returned by [`distantFuture`](distantfuture.md) as the date argument to wait indefinitely for the event to occur.

```objc
myEvent = [myWindow nextEventMatchingMask:myEventMask
    untilDate:[NSDate distantFuture]
    inMode:NSDefaultRunLoopMode
    dequeue:YES];
```

## See Also

### Getting Temporal Boundaries

- [`distantPast`](distantpast.md) — A date object representing a date in the distant past.
