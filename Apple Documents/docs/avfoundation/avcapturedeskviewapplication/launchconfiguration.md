---
title: "AVCaptureDeskViewApplication.LaunchConfiguration"
path: /documentation/avfoundation/avcapturedeskviewapplication/launchconfiguration
url: https://developer.apple.com/documentation/avfoundation/avcapturedeskviewapplication/launchconfiguration
kind: class
module: AVFoundation
platforms: "Mac Catalyst 16.1+, macOS 13.0+"
---

# AVCaptureDeskViewApplication.LaunchConfiguration

*Class*

An object that configures how to present Desk View.

**Availability:** Mac Catalyst 16.1+, macOS 13.0+

```swift
class LaunchConfiguration
```

## Overview

Use this object to specify the frame for Desk View when it launches, and when to execute the completion handler. You can specify whether to perform the completion handler as soon as Desk View is visible to the user, or only after they start Desk View.

## Topics

### Customizing the presentation

- [`mainWindowFrame`](launchconfiguration/mainwindowframe.md) — The frame for Desk View after it launches.
- [`requiresSetUpModeCompletion`](launchconfiguration/requiressetupmodecompletion.md) — A Boolean value that specifies whether the system requires the user to complete setup mode before it executes the completion handler.

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Presenting the Desk View app

- [`present(completionHandler:)`](present(completionhandler_)~5628f8.md) — Launches Desk View with no additional configuration and then performs a completion handler if you specify it.
- [`present(launchConfiguration:completionHandler:)`](present(launchconfiguration_completionhandler_)~b6c7b1.md) — Launches Desk View with the configuration and completion handler that you specify.
