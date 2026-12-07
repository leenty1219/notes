---
title: "cancelPreviousPerformRequests(withTarget:selector:object:)"
path: /documentation/objectivec/nsobject-swift.class/cancelpreviousperformrequests(withtarget:selector:object:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/cancelpreviousperformrequests(withtarget:selector:object:)
kind: method
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# cancelPreviousPerformRequests(withTarget:selector:object:)

*Type Method*

Cancels perform requests previously registered with [`perform(_:with:afterDelay:)`](perform(__with_afterdelay_)~beae89.md).

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class func cancelPreviousPerformRequests(withTarget aTarget: Any, selector aSelector: Selector, object anArgument: Any?)
```

## Parameters

- `aTarget`: The target for requests previously registered with the [`perform(_:with:afterDelay:)`](perform(__with_afterdelay_)~beae89.md) instance method
- `aSelector`: The [Selector](https://developer.apple.com/library/archive/documentation/General/Conceptual/DevPedia-CocoaCore/Selector.html#//apple_ref/doc/uid/TP40008195-CH48) for requests previously registered with the [`perform(_:with:afterDelay:)`](perform(__with_afterdelay_)~beae89.md) instance method.
- `anArgument`: The argument for requests previously registered with the [`perform(_:with:afterDelay:)`](perform(__with_afterdelay_)~beae89.md) instance method. Argument equality is determined using [`isEqual(_:)`](../nsobjectprotocol/isequal(__)~bb77a6.md), so the value need not be the same object that was passed originally. Pass `nil` to match a request for `nil` that was originally passed as the argument.

## Discussion

All perform requests are canceled that have the same target as `aTarget`, argument as `anArgument`, and selector as `aSelector`. This method removes perform requests only in the current run loop, not all run loops.

## See Also

### Sending Messages

- [`perform(_:with:afterDelay:)`](perform(__with_afterdelay_)~beae89.md) — Invokes a method of the receiver on the current thread using the default mode after a delay.
- [`perform(_:with:afterDelay:inModes:)`](perform(__with_afterdelay_inmodes_)~64f0ed.md) — Invokes a method of the receiver on the current thread using the specified modes after a delay.
- [`performSelector(onMainThread:with:waitUntilDone:)`](performselector(onmainthread_with_waituntildone_)~420ea6.md) — Invokes a method of the receiver on the main thread using the default mode.
- [`performSelector(onMainThread:with:waitUntilDone:modes:)`](performselector(onmainthread_with_waituntildone_modes_)~cdae13.md) — Invokes a method of the receiver on the main thread using the specified modes.
- [`perform(_:on:with:waitUntilDone:)`](perform(__on_with_waituntildone_)~1b07e6.md) — Invokes a method of the receiver on the specified thread using the default mode.
- [`perform(_:on:with:waitUntilDone:modes:)`](perform(__on_with_waituntildone_modes_)~c934af.md) — Invokes a method of the receiver on the specified thread using the specified modes.
- [`performSelector(inBackground:with:)`](performselector(inbackground_with_)~6a193b.md) — Invokes a method of the receiver on a new background thread.
- [`cancelPreviousPerformRequests(withTarget:)`](cancelpreviousperformrequests(withtarget_)~b46f4c.md) — Cancels perform requests previously registered with the [`perform(_:with:afterDelay:)`](perform(__with_afterdelay_)~beae89.md) instance method.
