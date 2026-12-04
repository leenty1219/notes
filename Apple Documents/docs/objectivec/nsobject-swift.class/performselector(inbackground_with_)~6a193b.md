---
title: "performSelector(inBackground:with:)"
path: /documentation/objectivec/nsobject-swift.class/performselector(inbackground:with:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/performselector(inbackground:with:)
kind: method
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# performSelector(inBackground:with:)

*Instance Method*

Invokes a method of the receiver on a new background thread.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func performSelector(inBackground aSelector: Selector, with arg: Any?)
```

## Parameters

- `aSelector`: A [Selector](https://developer.apple.com/library/archive/documentation/General/Conceptual/DevPedia-CocoaCore/Selector.html#//apple_ref/doc/uid/TP40008195-CH48) that identifies the method to invoke. The method should not have a significant return value and should take a single argument of type id, or no arguments.
- `arg`: The argument to pass to the method when it is invoked. Pass `nil` if the method does not take an argument.

## Discussion

This method creates a new thread in your application, putting your application into multithreaded mode if it was not already. The method represented by `aSelector` must set up the thread environment just as you would for any other new thread in your program. For more information about how to configure and run threads, see [Threading Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Multithreading/Introduction/Introduction.html#//apple_ref/doc/uid/10000057i).

## See Also

### Sending Messages

- [`perform(_:with:afterDelay:)`](perform(__with_afterdelay_)~beae89.md) — Invokes a method of the receiver on the current thread using the default mode after a delay.
- [`perform(_:with:afterDelay:inModes:)`](perform(__with_afterdelay_inmodes_)~64f0ed.md) — Invokes a method of the receiver on the current thread using the specified modes after a delay.
- [`performSelector(onMainThread:with:waitUntilDone:)`](performselector(onmainthread_with_waituntildone_)~420ea6.md) — Invokes a method of the receiver on the main thread using the default mode.
- [`performSelector(onMainThread:with:waitUntilDone:modes:)`](performselector(onmainthread_with_waituntildone_modes_)~cdae13.md) — Invokes a method of the receiver on the main thread using the specified modes.
- [`perform(_:on:with:waitUntilDone:)`](perform(__on_with_waituntildone_)~1b07e6.md) — Invokes a method of the receiver on the specified thread using the default mode.
- [`perform(_:on:with:waitUntilDone:modes:)`](perform(__on_with_waituntildone_modes_)~c934af.md) — Invokes a method of the receiver on the specified thread using the specified modes.
- [`cancelPreviousPerformRequests(withTarget:)`](cancelpreviousperformrequests(withtarget_)~b46f4c.md) — Cancels perform requests previously registered with the [`perform(_:with:afterDelay:)`](perform(__with_afterdelay_)~beae89.md) instance method.
- [`cancelPreviousPerformRequests(withTarget:selector:object:)`](cancelpreviousperformrequests(withtarget_selector_object_)~e4aa19.md) — Cancels perform requests previously registered with [`perform(_:with:afterDelay:)`](perform(__with_afterdelay_)~beae89.md).
