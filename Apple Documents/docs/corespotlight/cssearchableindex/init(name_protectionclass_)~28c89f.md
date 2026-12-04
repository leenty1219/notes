---
title: "init(name:protectionClass:)"
path: /documentation/corespotlight/cssearchableindex/init(name:protectionclass:)
url: https://developer.apple.com/documentation/corespotlight/cssearchableindex/init(name:protectionclass:)
kind: init
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# init(name:protectionClass:)

*Initializer*

Returns an on-device index with the specified name and data protection class.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
init(name: String, protectionClass: FileProtectionType?)
```

## Parameters

- `name`: A name that pertains to your custom organization.
- `protectionClass`: The file protection class. Acceptable values are [`none`](../../foundation/fileprotectiontype/none.md), [`complete`](../../foundation/fileprotectiontype/complete.md), [`completeUnlessOpen`](../../foundation/fileprotectiontype/completeunlessopen.md), or [`completeUntilFirstUserAuthentication`](../../foundation/fileprotectiontype/completeuntilfirstuserauthentication.md).

## Return Value

An index that can handle items within the specified protection class.

## Mentioned in

- [Adding your app’s content to Spotlight indexes](../adding-your-app-s-content-to-spotlight-indexes.md)

## Discussion

Use this method to specify a protection class for an index. You can specify a default protection class for index items in the entitlements for your app.

## See Also

### Creating an index

- [`default()`](default().md) — Returns the default on-device index.
- [`init(name:)`](init(name_)~532708.md) — Returns an on-device index with the specified name.
