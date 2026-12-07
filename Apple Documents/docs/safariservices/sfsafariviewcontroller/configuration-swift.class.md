---
title: "SFSafariViewController.Configuration"
path: /documentation/safariservices/sfsafariviewcontroller/configuration-swift.class
url: https://developer.apple.com/documentation/safariservices/sfsafariviewcontroller/configuration-swift.class
kind: class
module: Safari Services
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# SFSafariViewController.Configuration

*Class*

A configuration object that defines how a Safari view controller should be initialized.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
class Configuration
```

## Overview

Use a configuration object with the [`init(url:configuration:)`](init(url_configuration_)-305vl~95fc1b.md) method to initialize your view controller.

## Topics

### Configuring a Safari View Controller

- [`entersReaderIfAvailable`](configuration-swift.class/entersreaderifavailable.md) — A value that specifies whether Safari should enter Reader mode, if it is available.
- [`barCollapsingEnabled`](configuration-swift.class/barcollapsingenabled.md)
- [`eventAttribution`](configuration-swift.class/eventattribution.md) — An object you use to send tap event attribution data to the browser for Private Click Measurement.

### Instance Properties

- [`activityButton`](configuration-swift.class/activitybutton.md)

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Creating a View Controller

- [`init(url:configuration:)`](init(url_configuration_)-305vl~95fc1b.md) — Initializes and configures a Safari view controller that loads the specified URL.
- [`init(url:)`](init(url_)-5kpkn~12d376.md) — Initializes a Safari view controller that loads the specified URL.
- [`init(url:entersReaderIfAvailable:)`](init(url_entersreaderifavailable_)-3aatz~7179b5.md) — Initializes a Safari view controller that will load the specified URL, entering Reader mode if Reader mode is requested and available. *(deprecated)*
