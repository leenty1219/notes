---
title: "CLMonitoringRecord"
path: /documentation/corelocation/clmonitoringrecord
url: https://developer.apple.com/documentation/corelocation/clmonitoringrecord
kind: class
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+"
---

# CLMonitoringRecord

*Class*

An object that represents a condition and its associated information that a location monitor is monitoring.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+

```occ
@interface CLMonitoringRecord : NSObject
```

## Overview

When handling a new [`CLMonitoringEvent`](clmonitoringevent.md), the `CLMonitoringRecord` available for the indicated identifier from the [`CLMonitor`](clmonitor-2r51v.md) contains the prior event. The `CLMonitoringRecord` updates with the new event when the handling is complete.

## Topics

### Event properties

- [`condition`](clmonitoringrecord/condition.md) — The condition that the framework is monitoring events for.
- [`lastEvent`](clmonitoringrecord/lastevent.md) — An object that contains the specifics of the most recent event.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Location monitor events

- [`CLMonitoringEvent`](clmonitoringevent.md) — The object that the framework passes to the monitor’s callback handler upon receiving an event.
