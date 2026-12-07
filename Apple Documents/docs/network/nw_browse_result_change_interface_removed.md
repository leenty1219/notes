---
title: "nw_browse_result_change_interface_removed"
path: /documentation/network/nw_browse_result_change_interface_removed
url: https://developer.apple.com/documentation/network/nw_browse_result_change_interface_removed
kind: var
module: Network
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+"
---

# nw_browse_result_change_interface_removed

*Global Variable*

The service was no longer discovered over a certain interface.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 6.0+

```swift
var nw_browse_result_change_interface_removed: Int { get }
```

## See Also

### Browse Result Change Flags

- [`nw_browse_result_change_invalid`](nw_browse_result_change_invalid.md) — The comparison was invallid.
- [`nw_browse_result_change_identical`](nw_browse_result_change_identical.md) — The compared services are identical.
- [`nw_browse_result_change_result_added`](nw_browse_result_change_result_added.md) — A new service was discovered.
- [`nw_browse_result_change_result_removed`](nw_browse_result_change_result_removed.md) — A previously discovered service was removed.
- [`nw_browse_result_change_txt_record_changed`](nw_browse_result_change_txt_record_changed.md) — The service’s associated TXT record changed.
- [`nw_browse_result_change_interface_added`](nw_browse_result_change_interface_added.md) — The service was discovered over a new interface.
