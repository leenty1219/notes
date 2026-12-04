---
title: "externalContentProtectionStatus"
path: /documentation/avfoundation/avcontentkey/externalcontentprotectionstatus
url: https://developer.apple.com/documentation/avfoundation/avcontentkey/externalcontentprotectionstatus
kind: property
module: AVFoundation
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+"
---

# externalContentProtectionStatus

*Instance Property*

The external protection status for the content key based on all attached displays.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+

```swift
var externalContentProtectionStatus: AVExternalContentProtectionStatus { get }
```

## Discussion

This property isn’t key-value observable. Instead, use the [`contentKeySession(_:externalProtectionStatusDidChangeFor:)`](../avcontentkeysessiondelegate/contentkeysession(__externalprotectionstatusdidchangefor_)~27e83f.md) delegate method to monitor changes to this value.

## See Also

### Inspecting protection status

- [`revoke()`](revoke().md)
