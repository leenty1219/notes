---
title: "init(identifier:)"
path: /documentation/cloudkit/ckcontainer/init(identifier:)
url: https://developer.apple.com/documentation/cloudkit/ckcontainer/init(identifier:)
kind: init
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# init(identifier:)

*Initializer*

Creates a container for the specified identifier.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
init(identifier containerIdentifier: String)
```

## Parameters

- `containerIdentifier`: The bundle identifier of the app with the container that you want to access. The bundle identifier must be in the app’s `com.apple.developer.icloud-container-identifiers` entitlement. This parameter must not be `nil`.

## Discussion

The specified identifier must correspond to one of the containers in the iCloud capabilities section of your Xcode project. Including the identifier with your app’s capabilities adds the corresponding entitlements to your app. To access your app’s default container, use the [`default()`](default().md) method instead.

## See Also

### Creating Containers

- [`default()`](default().md) — Returns the app’s default container.
