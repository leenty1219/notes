---
title: "CMClock"
path: /documentation/coremedia/cmclock
url: https://developer.apple.com/documentation/coremedia/cmclock
kind: class
module: Core Media
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMClock

*Class*

An object that represents a source of time.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
class CMClock
```

## Overview

A clock represents a source of time information: a piece of hardware that measures the passage of time. One example of a clock is the host time clock, accessible via [`CMClockGetHostTimeClock()`](cmclockgethosttimeclock().md). It measures time using the CPU system clock, which in macOS is `mach_absolute_time()`. Every audio device is also a clock because the audio samples that it outputs or inputs each have a defined duration (for example, 1/48000 of a second for 48 kHz audio).

`CMClocks` are read-only; they cannot be stopped or started, and the current time cannot be set. A `CMClock` has one primary function, [`CMClockGetTime(_:)`](cmclockgettime(__)~b0779e.md), which tells what time it is now. Additionally, the `CMSync` infrastructure monitors relative drift between `CMClocks`.

## Topics

### Inspecting a Clock

- [`time`](cmclock/time.md) — The current time.
- [`typeID`](cmclock/typeid.md) — The Core Foundation identifier that corresponds to the clock structure.

### Stopping a Clock

- [`invalidate()`](cmclock/invalidate().md) — Stops the clock.

### Getting the Host Time

- [`hostTimeClock`](cmclock/hosttimeclock.md) — The singleton clock that the system identifies as host time.

### Getting Time and Devices

- [`anchorTime()`](cmclock/anchortime().md) — Returns the current time from a clock and the matching time from the clock’s reference clock.
- [`audioDevice()`](cmclock/audiodevice().md) — Returns the audio device the clock tracks.
- [`setAudioDeviceID(_:)`](cmclock/setaudiodeviceid(__)~9e76db.md) — Sets the audio device by using the device identifier.
- [`setAudioDeviceUID(_:)`](cmclock/setaudiodeviceuid(__)~5bbdf7.md) — Sets the audio device by using the unique device identifier.

### Determining Time Drift

- [`mightDrift(relativeTo:)`](cmclock/mightdrift(relativeto_)~e5dd02.md) — Returns a Boolean value that indicates whether it’s possible for one timebase or clock to drift relative to another.

### Converting Time

- [`convertHostTimeToSystemUnits(_:)`](cmclock/converthosttimetosystemunits(__)~d778e7.md) — Converts a host time from a time structure to the host time’s native units.
- [`convertSystemUnitsToHostTime(_:)`](cmclock/convertsystemunitstohosttime(__)~091d48.md) — Converts a host time from native units to a time structure.

### Constants

- [`CMClock.Error`](cmclock/error.md) — Constants that describe clock errors.

### Structures

- [`CMClock.DisplayGenlockModeChangedMessage`](cmclock/displaygenlockmodechangedmessage.md) — A message delivered when the display mode changes from genlock to non-genlock or vice versa.
- [`CMClock.StartTimePattern`](cmclock/starttimepattern.md)

### Initializers

- [`init(referencing:)`](cmclock/init(referencing_)~e960e6.md)

### Instance Properties

- [`implementsPreferredStartTimePattern`](cmclock/implementspreferredstarttimepattern.md) — Indicates whether this clock implements preferred start time patterns.

### Instance Methods

- [`nextPreferredStartTimePattern()`](cmclock/nextpreferredstarttimepattern().md) — Returns the pattern of preferred start times, such as for synchronization with an external genlock signal.

### Type Aliases

- [`CMClock.T`](cmclock/t.md)

### Type Properties

- [`genlockClock`](cmclock/genlockclock.md)
- [`isAnyDisplaySynchronizedToLockedGenlockSignal`](cmclock/isanydisplaysynchronizedtolockedgenlocksignal.md)

### Default Implementations

- [CMSyncProtocol Implementations](cmclock/cmsyncprotocol-implementations.md)

## Relationships

### Conforms To

- [`CMSyncProtocol`](cmsyncprotocol.md) — A type that provides behavior for syncing time.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data Types

- [`CMClockOrTimebase`](cmclockortimebase.md) — A type you use in argument lists and function results to indicate that you can pass either a clock or timebase.
- [`CMClockGetTypeID()`](cmclockgettypeid().md) — Returns the core foundation type identifier of a clock type.
