---
title: "NSFileProviderServiceName"
path: /documentation/foundation/nsfileproviderservicename
url: https://developer.apple.com/documentation/foundation/nsfileproviderservicename
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSFileProviderServiceName

*Structure*

The name used to identify a File Provider service.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct NSFileProviderServiceName
```

## Discussion

The team providing the protocol also defines the name. To create a new service’s name:

- Use reverse domain name notation for the interfaces name (for example, `com.example.MyInterface`).
- (Optional) Incorporate versioning by appending a version number to the end of the name (`com.example.MyInterface.v2`).

For more information on defining a service’s protocol, see [Defining the Service’s Protocol](nsfileproviderservice.md#Defining-the-Services-Protocol).

## Topics

### Initializers

- [`init(_:)`](nsfileproviderservicename/init(__)~00a2b9.md) — Instantiates a new service name from the provided string.
- [`init(rawValue:)`](nsfileproviderservicename/init(rawvalue_)~856649.md) — Instantiates a new service name from the provided string.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing file provider services

- [`getFileProviderServicesForItem(at:completionHandler:)`](filemanager/getfileproviderservicesforitem(at_completionhandler_)~a73c02.md) — Returns the services provided by the File Provider extension that manages the item at the given URL.
- [`NSFileProviderService`](nsfileproviderservice.md) — A service that provides a custom communication channel between your app and a File Provider extension.
