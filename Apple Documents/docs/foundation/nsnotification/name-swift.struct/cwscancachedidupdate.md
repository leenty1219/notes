---
title: "CWScanCacheDidUpdate"
path: /documentation/foundation/nsnotification/name-swift.struct/cwscancachedidupdate
url: https://developer.apple.com/documentation/foundation/nsnotification/name-swift.struct/cwscancachedidupdate
kind: property
module: Foundation
platforms: "macOS 10.7+ (deprecated 10.10)"
---

# CWScanCacheDidUpdate

*Type Property*

**Availability:** macOS 10.7+ (deprecated 10.10)

```swift
static let CWScanCacheDidUpdate: NSNotification.Name
```

## Discussion

Posted when new entries are added to the scan cache, or existing entries are updated with more current information. The *object* for this notification is the corresponding BSD interface name. This notification does not contain a *userInfo* dictionary.

## See Also

### Core WLAN

- [`CWBSSIDDidChange`](cwbssiddidchange.md) *(deprecated)*
- [`CWCountryCodeDidChange`](cwcountrycodedidchange.md) *(deprecated)*
- [`CWLinkDidChange`](cwlinkdidchange.md) *(deprecated)*
- [`CWLinkQualityDidChange`](cwlinkqualitydidchange.md) *(deprecated)*
- [`CWModeDidChange`](cwmodedidchange.md) *(deprecated)*
- [`CWPowerDidChange`](cwpowerdidchange.md) *(deprecated)*
- [`CWSSIDDidChange`](cwssiddidchange.md) *(deprecated)*
