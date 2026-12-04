---
title: "OSSignposter"
path: /documentation/os/ossignposter
url: https://developer.apple.com/documentation/os/ossignposter
kind: struct
module: os
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# OSSignposter

*Structure*

An object for measuring task performance using the unified logging system.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
struct OSSignposter
```

## Mentioned in

- [Recording Performance Data](recording-performance-data.md)

## Overview

Signposts allow you to record meaningful information about the duration of your app’s tasks using the same subsystems and categories that you use for logging. Use `OSSignposter` to create signposted intervals in your code, and then use Instruments’ `os_signposts` instrument to record those intervals as you run your app and perform the actions to measure. Instruments displays signpost data visually in a timeline.

![An image that shows several signposted intervals on a timeline in Instruments. The first interval has a highlight and displays the OS signpost icon at its start and end. The icons represent the calls in code that begin and end the signposted interval.](https://developer.apple.com/images/com.apple.os/media-3855979@2x.png)

To add a signposted interval, create a signpost ID — an identifier that disambiguates intervals that have the same name, subsystem, and category, and that exist within the same scope — and then add a call to one of the class’s `beginInterval` methods just before the code you want to measure. Retain the interval state it returns, and end the interval by passing that state to one of the class’s `endInterval` methods, which you call immediately after the measured code. A signposter uses interval state to enforce a number of runtime assertions, the behavior of which depends on your app’s build configuration. For more information, see [`OSSignpostIntervalState`](ossignpostintervalstate.md). A signposted interval consists of one begin call and one end call only.

`OSSignposter` also provides functionality to signpost a closure, and to emit individual signposts that don’t have a duration that you can use to highlight points of interest, such as when the user taps a button or performs a specific gesture.

## Topics

### Creating a Signposter

- [`init()`](ossignposter/init().md) — Creates a signposter that uses the default subsystem.
- [`init(subsystem:category:)`](ossignposter/init(subsystem_category_)-94xpb~f3b0a5.md) — Creates a signposter that uses the specified subsystem and category.
- [`init(subsystem:category:)`](ossignposter/init(subsystem_category_)-4vdri~41fe04.md) — Creates a signposter that uses the specified subsystem and system-defined log category.
- [`init(logger:)`](ossignposter/init(logger_)~953f0e.md) — Creates a signposter that uses the subsystem and category of an existing logger.
- [`init(logHandle:)`](ossignposter/init(loghandle_)~caf3d3.md) — Creates a signposter that uses the subsystem and category of an existing log.
- [`disabled`](ossignposter/disabled.md) — A shared signposter that doesn’t emit signposts at runtime.

### Getting State

- [`isEnabled`](ossignposter/isenabled.md) — A Boolean value that indicates whether the signposter can emit signposts.

### Generating Signpost IDs

- [`makeSignpostID()`](ossignposter/makesignpostid().md) — Returns an identifier that’s unique within the scope of the signposter.
- [`makeSignpostID(from:)`](ossignposter/makesignpostid(from_)~ef99e6.md) — Returns an identifier that the signposter derives from the specified object.
- [`OSSignpostID`](ossignpostid.md) — An identifier that disambiguates signposted intervals.

### Starting a Signposted Interval

- [`beginInterval(_:id:)`](ossignposter/begininterval(__id_)~dbfa27.md) — Begins a signposted interval.
- [`beginInterval(_:id:_:)`](ossignposter/begininterval(__id___)~73cacc.md) — Begins a signposted interval and attaches the specified message.
- [`beginAnimationInterval(_:id:)`](ossignposter/beginanimationinterval(__id_)~5fc7d4.md) — Begins a signposted interval for measuring an animation.
- [`beginAnimationInterval(_:id:_:)`](ossignposter/beginanimationinterval(__id___)~ccb163.md) — Begins a signposted interval for measuring an animation, and attaches a message.
- [`OSSignpostIntervalState`](ossignpostintervalstate.md) — An object that tracks the state of a signposted interval.
- [`SignpostMetadata`](signpostmetadata.md) — The type that represents a message you attach to a signpost.

### Stopping a Signposted Interval

- [`endInterval(_:_:)`](ossignposter/endinterval(____)~5a993d.md) — Ends the signposted interval that corresponds to the specified name and state.
- [`endInterval(_:_:_:)`](ossignposter/endinterval(______)~d5ccb8.md) — Ends a signposted interval and attaches the specified message.

### Measuring a Closure

- [`withIntervalSignpost(_:id:around:)`](ossignposter/withintervalsignpost(__id_around_)~41489f.md) — Measures the execution of the specified closure.
- [`withIntervalSignpost(_:id:_:around:)`](ossignposter/withintervalsignpost(__id___around_)~af3a37.md) — Measures the execution of a closure and attaches the specified message.

### Emitting Individual Signposts

- [`emitEvent(_:id:)`](ossignposter/emitevent(__id_)~4e28d9.md) — Marks a point of interest in time.
- [`emitEvent(_:id:_:)`](ossignposter/emitevent(__id___)~755cee.md) — Marks a point of interest in time and attaches the specified message.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Measure Events

- [Recording Performance Data](recording-performance-data.md) — Add signposts to record interesting time-based events.
- [Legacy Signpost Symbols](legacy-signpost-symbols.md) — Migrate your code away from using these legacy symbols.
- [`OSSignpostType`](ossignposttype.md) — The different kinds of signpost. *(deprecated)*
- [`os_signpost_id_t`](os_signpost_id_t.md) — An identifier you use to distinguish between signposts that have the same name and destination log.
