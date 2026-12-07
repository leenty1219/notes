---
title: "AVDisplayCriteria"
path: /documentation/avfoundation/avdisplaycriteria
url: https://developer.apple.com/documentation/avfoundation/avdisplaycriteria
kind: class
module: AVFoundation
platforms: "tvOS 11.2+, visionOS 1.0+"
---

# AVDisplayCriteria

*Class*

An object the system uses to guide the selection of a display mode in tvOS.

**Availability:** tvOS 11.2+, visionOS 1.0+

```swift
class AVDisplayCriteria
```

## Overview

In tvOS, this object provides the display criteria that an [`AVDisplayManager`](../avkit/avdisplaymanager.md) uses to set an appropriate display mode, such as switching to HDR, when presenting a video asset. If your app uses [`AVPlayerViewController`](../avkit/avplayerviewcontroller.md) for its player user interface, the system automatically applies the display critera when it presents the asset. If you use a custom player interface, load the value of an asset’s [`preferredDisplayCriteria`](avpartialasyncproperty/preferreddisplaycriteria.md) property and set it on the window’s [`avDisplayManager`](../uikit/uiwindow/avdisplaymanager.md) object.

> **Important**
>
>  Most apps don’t create instances of this class, and instead retrieve the preferred display criteria from a media asset. If your app doesn’t use [`AVAsset`](avasset.md), such as a streaming app that renders sample buffers using [`AVSampleBufferDisplayLayer`](avsamplebufferdisplaylayer.md), you can manually create an instance using the [`init(refreshRate:formatDescription:)`](avdisplaycriteria/init(refreshrate_formatdescription_)~7772a7.md) initializer.

## Topics

### Create a display criteria

- [`init(refreshRate:formatDescription:)`](avdisplaycriteria/init(refreshrate_formatdescription_)~7772a7.md) — Creates a display criteria object with the specified refresh rate and format description.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Loading asset preferences

- [`preferredRate`](avpartialasyncproperty/preferredrate.md) — The asset’s rate preference for playing its media.
- [`preferredVolume`](avpartialasyncproperty/preferredvolume-20mb3.md) — The asset’s volume preference for playing its audible media.
- [`preferredTransform`](avpartialasyncproperty/preferredtransform-80d13.md) — The asset’s transform preference to apply to its visual content during presentation or processing.
- [`preferredDisplayCriteria`](avpartialasyncproperty/preferreddisplaycriteria.md) — The asset’s display mode preference for optimal playback of its content.
