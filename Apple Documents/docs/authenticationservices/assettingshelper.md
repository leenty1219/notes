---
title: "ASSettingsHelper"
path: /documentation/authenticationservices/assettingshelper
url: https://developer.apple.com/documentation/authenticationservices/assettingshelper
kind: class
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# ASSettingsHelper

*Class*

A class that opens Settings and navigates to the settings for configuring credential providers.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
class ASSettingsHelper
```

## Topics

### Opening the Settings app

- [`openCredentialProviderAppSettings(completionHandler:)`](assettingshelper/opencredentialproviderappsettings(completionhandler_)~ff2187.md) — Open the Settings app and navigate to the AutoFill provider settings.
- [`openVerificationCodeAppSettings(completionHandler:)`](assettingshelper/openverificationcodeappsettings(completionhandler_)~f76dff.md) — Open the Settings app and navigate to the verification code provider settings.

### Type Methods

- [`requestToTurnOnCredentialProviderExtension(completionHandler:)`](assettingshelper/requesttoturnoncredentialproviderextension(completionhandler_)~8a7cd5.md) — Call this method from your containing app to request to turn on a contained Credential Provider Extension. If the extension is not currently enabled, a prompt will be shown to allow it to be turned on. The completion handler is called wi...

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
