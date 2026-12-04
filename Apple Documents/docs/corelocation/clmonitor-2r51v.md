---
title: "CLMonitor"
path: /documentation/corelocation/clmonitor-2r51v
url: https://developer.apple.com/documentation/corelocation/clmonitor-2r51v
kind: class
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+"
---

# CLMonitor

*Class*

An object that monitors the conditions you add to it.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+

```swift
actor CLMonitor
```

## Mentioned in

- [Handling location updates in the background](handling-location-updates-in-the-background.md)

## Overview

Use `CLMonitor` to monitor for and observe events such as the entry to a specific geographic area or proximity to a beacon with characteristics that you specify.

This service is unavailable in a compatible iPad or iPhone app running in visionOS.

## Topics

### Creating a monitor

- [`init(_:)`](clmonitor-2r51v/init(__)~00a2b9.md) — Creates a location monitor with the name you specify.

### Adding and removing conditions

- [`add(_:identifier:)`](clmonitor-2r51v/add(__identifier_)~284f00.md) — Adds the given condition for monitoring.
- [`add(_:identifier:assuming:)`](clmonitor-2r51v/add(__identifier_assuming_)~9d09f2.md) — Adds the monitoring condition with the identifier and initial state you specify.
- [`record(for:)`](clmonitor-2r51v/record(for_)~d7a93d.md) — A record that contains a condition and the most recent event your app receives.
- [`remove(_:)`](clmonitor-2r51v/remove(__)~429b14.md) — Removes the condition and its enclosed record associated with the identifier you provide.

### Accessing the location monitor’s identifiers

- [`identifiers`](clmonitor-2r51v/identifiers.md) — An array that contains the identifiers of the conditions the framework is monitoring.

### Accessing the monitor’s events

- [`events`](clmonitor-2r51v/events-swift.property.md) — An asynchronous sequence of events that represent the conditions the monitor object observes.

### Monitor conditions

- [`CLMonitor.BeaconIdentityCondition`](clmonitor-2r51v/beaconidentitycondition.md) — A condition that describes the characteristics of a beacon.
- [`CLMonitor.CircularGeographicCondition`](clmonitor-2r51v/circulargeographiccondition.md) — A condition that describes a circular geographic area that a center point and radius define.

### Monitor events

- [`CLMonitor.Event`](clmonitor-2r51v/event.md) — An event object that the framework passes to the events sequence in the monitor.
- [`CLMonitor.Record`](clmonitor-2r51v/record.md) — A structure that represents a condition and its associated event information that the framework is monitoring.
- [`CLMonitor.Events`](clmonitor-2r51v/events-swift.struct.md) — A type that represents an asynchronous sequence of events.

## Relationships

### Conforms To

- [`Actor`](../swift/actor.md) — Common protocol to which all actors conform.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
