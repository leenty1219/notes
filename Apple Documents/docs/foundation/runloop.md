---
title: "RunLoop"
path: /documentation/foundation/runloop
url: https://developer.apple.com/documentation/foundation/runloop
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# RunLoop

*Class*

The programmatic interface to objects that manage input sources.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class RunLoop
```

## Mentioned in

- [Processing URL session data task results with Combine](processing-url-session-data-task-results-with-combine.md)

## Overview

A [`RunLoop`](runloop.md) object processes input for sources, such as mouse and keyboard events from the window system and [`Port`](port.md) objects. A [`RunLoop`](runloop.md) object also processes [`Timer`](timer.md) events.

Your application neither creates nor explicitly manages [`RunLoop`](runloop.md) objects. The system creates a [`RunLoop`](runloop.md) object as needed for each [`Thread`](thread.md) object, including the application’s main thread. If you need to access the current thread’s run loop, use the class method [`current`](runloop/current.md).

Note that from the perspective of [`RunLoop`](runloop.md), [`Timer`](timer.md) objects aren’t “input”—they’re a special type, and they don’t cause the run loop to return when they fire.

> **Warning**
>
>  The [`RunLoop`](runloop.md) class is generally not thread-safe, and you must call its methods only within the context of the current thread. Don’t call the methods of a [`RunLoop`](runloop.md) object running in a different thread, which might cause unexpected results.

## Topics

### Accessing Run Loops and Modes

- [`current`](runloop/current.md) — Returns the run loop for the current thread.
- [`currentMode`](runloop/currentmode.md) — The receiver’s current input mode.
- [`limitDate(forMode:)`](runloop/limitdate(formode_)~af4085.md) — Performs one pass through the run loop in the specified mode and returns the date at which the next timer is scheduled to fire.
- [`main`](runloop/main.md) — Returns the run loop of the main thread.
- [`getCFRunLoop()`](runloop/getcfrunloop().md) — Returns the receiver’s underlying run loop object.
- [`RunLoop.Mode`](runloop/mode.md) — Modes that a run loop operates in.

### Managing Timers

- [`add(_:forMode:)`](runloop/add(__formode_)-392ag~c1f554.md) — Registers a given timer with a given input mode.

### Managing Ports

- [`add(_:forMode:)`](runloop/add(__formode_)-6z982~9f21e8.md) — Adds a port as an input source to the specified mode of the run loop.
- [`remove(_:forMode:)`](runloop/remove(__formode_)~17db96.md) — Removes a port from the specified input mode of the run loop.

### Running a Loop

- [`run()`](runloop/run().md) — Puts the receiver into a permanent loop, during which time it processes data from all attached input sources.
- [`run(mode:before:)`](runloop/run(mode_before_)~06848d.md) — Runs the loop once, blocking for input in the specified mode until a given date.
- [`run(until:)`](runloop/run(until_)~55c669.md) — Runs the loop until the specified date, during which time it processes data from all attached input sources.
- [`acceptInput(forMode:before:)`](runloop/acceptinput(formode_before_)~f13e14.md) — Runs the loop once or until the specified date, accepting input only for the specified mode.

### Scheduling and Canceling Tasks

- [`perform(_:)`](runloop/perform(__)~91d546.md) — Schedules a block that the run loop invokes.
- [`perform(inModes:block:)`](runloop/perform(inmodes_block_)~22e863.md) — Schedules a block that the run loop invokes when it’s running in any of the specified modes.
- [`perform(_:target:argument:order:modes:)`](runloop/perform(__target_argument_order_modes_)~2af6ac.md) — Schedules the sending of a message on the receiver.
- [`cancelPerform(_:target:argument:)`](runloop/cancelperform(__target_argument_)~5703a5.md) — Cancels the sending of a previously scheduled message.
- [`cancelPerformSelectors(withTarget:)`](runloop/cancelperformselectors(withtarget_)~3b4003.md) — Cancels all outstanding ordered performs scheduled with a given target.

### Scheduling Combine Publishers

- [`schedule(options:_:)`](runloop/schedule(options___)~147d8b.md) — Performs the action at some time after the specified date, using the scheduler’s minimum tolerance.
- [`schedule(after:tolerance:options:_:)`](runloop/schedule(after_tolerance_options___)~2006c9.md) — Performs the action at some time after the specified date, using the specified tolerance and options.
- [`schedule(after:interval:tolerance:options:_:)`](runloop/schedule(after_interval_tolerance_options___)~b2d94d.md) — Performs the action at some time after the specified date, at the specified frequency, using the specified tolerance and options.
- [`minimumTolerance`](runloop/minimumtolerance.md) — The minimum tolerance the run loop scheduler allows.
- [`now`](runloop/now.md) — The run loop scheduler’s definition of the current moment in time.
- [`RunLoop.SchedulerTimeType`](runloop/schedulertimetype.md) — The scheduler time type that the run loop uses.
- [`RunLoop.SchedulerOptions`](runloop/scheduleroptions.md) — A set of options that affect the operation of the run loop scheduler.

### Default Implementations

- [Scheduler Implementations](runloop/scheduler-implementations.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Scheduler`](../combine/scheduler.md) — A protocol that defines when and how to execute a closure.

## See Also

### Run Loop Scheduling

- [`Timer`](timer.md) — A timer that fires after a certain time interval has elapsed, sending a specified message to a target object.
