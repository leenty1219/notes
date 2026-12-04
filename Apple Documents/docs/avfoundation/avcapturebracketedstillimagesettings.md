---
title: "AVCaptureBracketedStillImageSettings"
path: /documentation/avfoundation/avcapturebracketedstillimagesettings
url: https://developer.apple.com/documentation/avfoundation/avcapturebracketedstillimagesettings
kind: class
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# AVCaptureBracketedStillImageSettings

*Class*

The abstract superclass for bracketed photo capture settings.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
class AVCaptureBracketedStillImageSettings
```

## Overview

> **Note**
>
>  The `AVCaptureBracketedStillImageSettings` class must not be instantiated directly. You should create instances of the `AVCaptureManualExposureBracketedStillImageSettings` and `AVCaptureAutoExposureBracketedStillImageSettings` classes as appropriate.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVCaptureAutoExposureBracketedStillImageSettings`](avcaptureautoexposurebracketedstillimagesettings.md) — A configuration for defining bracketed photo captures in terms of bias relative to automatic exposure.
- [`AVCaptureManualExposureBracketedStillImageSettings`](avcapturemanualexposurebracketedstillimagesettings.md) — A configuration for defining bracketed photo captures in terms of specific exposure and ISO values.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Bracketed settings types

- [`AVCaptureAutoExposureBracketedStillImageSettings`](avcaptureautoexposurebracketedstillimagesettings.md) — A configuration for defining bracketed photo captures in terms of bias relative to automatic exposure.
- [`AVCaptureManualExposureBracketedStillImageSettings`](avcapturemanualexposurebracketedstillimagesettings.md) — A configuration for defining bracketed photo captures in terms of specific exposure and ISO values.
