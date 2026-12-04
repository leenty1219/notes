---
title: "CKOperation.Configuration"
path: /documentation/cloudkit/ckoperation/configuration-swift.class
url: https://developer.apple.com/documentation/cloudkit/ckoperation/configuration-swift.class
kind: class
module: CloudKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# CKOperation.Configuration

*Class*

An object that describes how a CloudKit operation behaves.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class Configuration
```

## Overview

All of the properties in `CKOperationConfiguration` have a default value. When determining which properties to apply to a CloudKit operation, consult the operation’s configuration property, as well as the [`defaultConfiguration`](../ckoperationgroup/defaultconfiguration.md) property of the group that the operation belongs to. These properties combine through the following rules:

| Group default configuration value | Operation configuration value | Value applied to operation |
|---|---|---|
| default value | default value | default value |
| default value | explicit value | operation.configuration explicit value |
| explicit value | default value | group.defaultConfiguration explicit value |
| explicit value | explicit value | operation.configuration explicit value |

## Topics

### Preparing a Configuration

- [`allowsCellularAccess`](configuration-swift.class/allowscellularaccess.md) — A Boolean value that indicates whether operations that use this configuration can send data over the cellular network.
- [`container`](configuration-swift.class/container.md) — The configuration’s container.
- [`isLongLived`](configuration-swift.class/islonglived.md) — A Boolean value that indicates whether the operations that use this configuration are long-lived.
- [`qualityOfService`](configuration-swift.class/qualityofservice.md) — The priority that the system uses when it allocates resources to the operations that use this configuration.
- [`timeoutIntervalForRequest`](configuration-swift.class/timeoutintervalforrequest.md) — The maximum amount of time that a request can take.
- [`timeoutIntervalForResource`](configuration-swift.class/timeoutintervalforresource.md) — The maximum amount of time that a resource request can take.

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
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Managing the Operation’s Configuration

- [`configuration`](configuration-swift.property.md) — The operation’s configuration.
- [`group`](group.md) — The operation’s group.
- [`longLivedOperationWasPersistedBlock`](longlivedoperationwaspersistedblock.md) — The closure to execute when the server begins to store callbacks for the long-lived operation.
