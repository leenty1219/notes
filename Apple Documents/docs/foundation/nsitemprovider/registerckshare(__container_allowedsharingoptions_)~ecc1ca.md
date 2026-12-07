---
title: "registerCKShare(_:container:allowedSharingOptions:)"
path: /documentation/foundation/nsitemprovider/registerckshare(_:container:allowedsharingoptions:)
url: https://developer.apple.com/documentation/foundation/nsitemprovider/registerckshare(_:container:allowedsharingoptions:)
kind: method
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# registerCKShare(_:container:allowedSharingOptions:)

*Instance Method*

Registers an existing collaboration object on a server.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
func registerCKShare(_ share: CKShare, container: CKContainer, allowedSharingOptions: CKAllowedSharingOptions = CKAllowedSharingOptions.standard)
```

## Parameters

- `share`: An existing [`CKShare`](../../cloudkit/ckshare.md) on the server.
- `container`: A [`CKContainer`](../../cloudkit/ckcontainer.md) the system uses to coordinate all the interactions between your app and the server.
- `allowedSharingOptions`: The [`CKAllowedSharingOptions`](../../cloudkit/ckallowedsharingoptions.md). The standard option is the default.

## Discussion

Use this method when a [`CKShare`](../../cloudkit/ckshare.md) currently exists on the server. When the system invokes the share sheet with a `CKShare` that you register with this method, it allows the owner to make modifications to the share settings, and allows a participant to view the share settings.

## See Also

### Registering CloudKit shares

- [`registerCloudKitShare(_:container:)`](registercloudkitshare(__container_)~486cb7.md) — Registers a CloudKit share for the user to modify.
- [`registerCloudKitShare(preparationHandler:)`](registercloudkitshare(preparationhandler_)~f3c7a8.md) — Registers a handler that prepares a new CloudKit share.
- [`registerCKShare(container:allowedSharingOptions:preparationHandler:)`](registerckshare(container_allowedsharingoptions_preparationhandler_)~5cc6cb.md) — Creates and registers a new collaboration object using a collection of records to share.
