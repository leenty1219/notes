---
title: "CTRadioAccessTechnologyDidChange"
path: /documentation/foundation/nsnotification/name-swift.struct/ctradioaccesstechnologydidchange
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/ctradioaccesstechnologydidchange
kind: property
module: Foundation
platforms: "iOS 7.0+ (deprecated 12.0), iPadOS 7.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# CTRadioAccessTechnologyDidChange

*Type Property*

The name of the notification indicating that the radio access technology changed for one of the services.

**Availability:** iOS 7.0+ (deprecated 12.0), iPadOS 7.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
static let CTRadioAccessTechnologyDidChange: NSNotification.Name
```

## Discussion

The notification’s [`object`](../object.md) is an [`NSString`](../../nsstring.md) that represents the service identifier of the service whose radio access technology has changed. Use this string as the key in [`serviceCurrentRadioAccessTechnology`](../../../coretelephony/cttelephonynetworkinfo/servicecurrentradioaccesstechnology.md) to get the value of the new radio access technology for the service.

## See Also

### Core Telephony

- [`CTServiceRadioAccessTechnologyDidChange`](ctserviceradioaccesstechnologydidchange.md) — A notification that posts when radio access technology changes.
