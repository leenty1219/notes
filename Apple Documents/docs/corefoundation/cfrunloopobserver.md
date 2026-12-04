---
title: "CFRunLoopObserver"
path: /documentation/corefoundation/cfrunloopobserver
url: https://developer.apple.com/documentation/corefoundation/cfrunloopobserver
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopObserver

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFRunLoopObserver
```

## Overview

A CFRunLoopObserver provides a general means to receive callbacks at different points within a running run loop. In contrast to sources, which fire when an asynchronous event occurs, and timers, which fire when a particular time passes, observers fire at special locations within the execution of the run loop, such as before sources are processed or before the run loop goes to sleep, waiting for an event to occur. Observers can be either one-time events or repeated every time through the run loop’s loop.

Each run loop observer can be registered in only one run loop at a time, although it can be added to multiple run loop modes within that run loop.

## Topics

### CFRunLoopObserver Miscellaneous Functions

- [`CFRunLoopObserverCreateWithHandler(_:_:_:_:_:)`](cfrunloopobservercreatewithhandler(__________)~49d6b3.md) — Creates a CFRunLoopObserver object with a block-based handler.
- [`CFRunLoopObserverCreate(_:_:_:_:_:_:)`](cfrunloopobservercreate(____________)~c996fb.md) — Creates a CFRunLoopObserver object with a function callback.
- [`CFRunLoopObserverDoesRepeat(_:)`](cfrunloopobserverdoesrepeat(__)~15bc46.md) — Returns a Boolean value that indicates whether a CFRunLoopObserver repeats.
- [`CFRunLoopObserverGetActivities(_:)`](cfrunloopobservergetactivities(__)~7684f4.md) — Returns the run loop stages during which an observer runs.
- [`CFRunLoopObserverGetContext(_:_:)`](cfrunloopobservergetcontext(____)~8fb49d.md) — Returns the context information for a CFRunLoopObserver object.
- [`CFRunLoopObserverGetOrder(_:)`](cfrunloopobservergetorder(__)~4d5c96.md) — Returns the ordering parameter for a CFRunLoopObserver object.
- [`CFRunLoopObserverGetTypeID()`](cfrunloopobservergettypeid().md) — Returns the type identifier for the CFRunLoopObserver opaque type.
- [`CFRunLoopObserverInvalidate(_:)`](cfrunloopobserverinvalidate(__)~6f5ebc.md) — Invalidates a CFRunLoopObserver object, stopping it from ever firing again.
- [`CFRunLoopObserverIsValid(_:)`](cfrunloopobserverisvalid(__)~609bae.md) — Returns a Boolean value that indicates whether a CFRunLoopObserver object is valid and able to fire.

### Callbacks

- [`CFRunLoopObserverCallBack`](cfrunloopobservercallback.md) — Callback invoked when a CFRunLoopObserver object is fired.

### Data Types

- [`CFRunLoopObserverContext`](cfrunloopobservercontext.md) — A structure that contains program-defined data and callbacks with which you can configure a CFRunLoopObserver object’s behavior.

### Constants

- [`CFRunLoopActivity`](cfrunloopactivity.md) — Run loop activity stages in which run loop observers can be scheduled.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Opaque Types

- [`CFAllocator`](cfallocator.md)
- [`CFArray`](cfarray.md)
- [`CFAttributedString`](cfattributedstring.md)
- [`CFBag`](cfbag.md)
- [`CFBinaryHeap`](cfbinaryheap.md)
- [`CFBitVector`](cfbitvector.md)
- [`CFBoolean`](cfboolean.md)
- [`CFBundle`](cfbundle.md)
- [`CFCalendar`](cfcalendar.md)
- [`CFCharacterSet`](cfcharacterset.md)
- [`CFData`](cfdata.md)
- [`CFDate`](cfdate.md)
- [`CFDateFormatter`](cfdateformatter.md)
- [`CFDictionary`](cfdictionary.md)
- [`CFError`](cferror.md)
