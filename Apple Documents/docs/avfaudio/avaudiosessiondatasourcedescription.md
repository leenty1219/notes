---
title: "AVAudioSessionDataSourceDescription"
path: /documentation/avfaudio/avaudiosessiondatasourcedescription
url: https://developer.apple.com/documentation/avfaudio/avaudiosessiondatasourcedescription
kind: class
module: AVFAudio
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioSessionDataSourceDescription

*Class*

An object that defines a data source for an audio input or output, giving information such as the source’s name, location, and orientation.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class AVAudioSessionDataSourceDescription
```

## Overview

You obtain data source descriptions from the shared [`AVAudioSession`](avaudiosession.md) object or the [`AVAudioSessionPortDescription`](avaudiosessionportdescription.md) objects corresponding to its input and output ports. Only built-in microphone ports on certain devices support the location, orientation, and polar pattern properties. If a port doesn’t support these features, the value of its [`dataSources`](avaudiosessionportdescription/datasources.md) property is `nil`.

This class is especially useful for differentiating between microphone configurations on devices having more than one built-in microphone. Such devices may also support signal processing features for spatial filtering, or *beamforming*, in which the system makes the device more sensitive to audio signals from a particular direction. See `Data Source Polar Patterns` for more information.

## Topics

### Identifying a data source

- [`dataSourceID`](avaudiosessiondatasourcedescription/datasourceid.md) — The system-assigned identifier for the data source.
- [`dataSourceName`](avaudiosessiondatasourcedescription/datasourcename.md) — A human-readable name for the data source.

### Retrieving the data source location

- [`location`](avaudiosessiondatasourcedescription/location.md) — The location of the data source on the device.
- [`AVAudioSession.Location`](avaudiosession/location.md) — Constants that describe the location of the data source on device.

### Retrieving the data source orientation

- [`orientation`](avaudiosessiondatasourcedescription/orientation.md) — The orientation of the data source relative to the device’s natural orientation.
- [`AVAudioSession.Orientation`](avaudiosession/orientation.md) — Constants that indicate the directions in which a data source can point, relative to the device’s natural orientation.

### Configuring microphone directivity

- [`selectedPolarPattern`](avaudiosessiondatasourcedescription/selectedpolarpattern.md) — The data source’s active polar pattern.
- [`supportedPolarPatterns`](avaudiosessiondatasourcedescription/supportedpolarpatterns.md) — The set of directivity configurations supported by the data source.
- [`preferredPolarPattern`](avaudiosessiondatasourcedescription/preferredpolarpattern.md) — The preferred directivity configuration for the data source.
- [`setPreferredPolarPattern(_:)`](avaudiosessiondatasourcedescription/setpreferredpolarpattern(__)~bec492.md) — Selects the preferred directivity configuration for the data source.
- [`AVAudioSession.PolarPattern`](avaudiosession/polarpattern.md) — Constants that describe the possible polar patterns of the data source on an iOS device.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring outputs

- [`outputDataSources`](avaudiosession/outputdatasources.md) — An array of available output data sources for the current audio route.
- [`outputDataSource`](avaudiosession/outputdatasource.md) — The currently selected output data source.
- [`setOutputDataSource(_:)`](avaudiosession/setoutputdatasource(__)~368ad9.md) — Sets the output data source for an audio session.
- [`overrideOutputAudioPort(_:)`](avaudiosession/overrideoutputaudioport(__)~b7e163.md) — Temporarily changes the current audio route.
