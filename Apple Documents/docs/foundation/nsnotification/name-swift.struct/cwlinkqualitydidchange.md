---
title: "CWLinkQualityDidChange"
path: /documentation/foundation/nsnotification/name-swift.struct/cwlinkqualitydidchange
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/cwlinkqualitydidchange
kind: property
module: Foundation
platforms: "macOS 10.7+ (deprecated 10.10)"
---

# CWLinkQualityDidChange

*Type Property*

**Availability:** macOS 10.7+ (deprecated 10.10)

```swift
static let CWLinkQualityDidChange: NSNotification.Name
```

## Discussion

Posted when the link quality for any WLAN interface changes. The *object* for this notification is the corresponding BSD interface name. The *userInfo* dictionary for this notification contains the current RSSI and current transmit rate for the given CoreWLAN interface.

## See Also

### Core WLAN

- [`CWBSSIDDidChange`](cwbssiddidchange.md) *(deprecated)*
- [`CWCountryCodeDidChange`](cwcountrycodedidchange.md) *(deprecated)*
- [`CWLinkDidChange`](cwlinkdidchange.md) *(deprecated)*
- [`CWModeDidChange`](cwmodedidchange.md) *(deprecated)*
- [`CWPowerDidChange`](cwpowerdidchange.md) *(deprecated)*
- [`CWSSIDDidChange`](cwssiddidchange.md) *(deprecated)*
- [`CWScanCacheDidUpdate`](cwscancachedidupdate.md) *(deprecated)*
