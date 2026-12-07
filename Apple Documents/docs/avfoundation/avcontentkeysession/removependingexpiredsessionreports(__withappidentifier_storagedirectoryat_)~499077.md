---
title: "removePendingExpiredSessionReports(_:withAppIdentifier:storageDirectoryAt:)"
path: /documentation/avfoundation/avcontentkeysession/removependingexpiredsessionreports(_:withappidentifier:storagedirectoryat:)
url: https://developer.apple.com/documentation/avfoundation/avcontentkeysession/removependingexpiredsessionreports(_:withappidentifier:storagedirectoryat:)
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# removePendingExpiredSessionReports(_:withAppIdentifier:storageDirectoryAt:)

*Type Method*

Removes expired session reports from storage.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class func removePendingExpiredSessionReports(_ expiredSessionReports: [Data], withAppIdentifier appIdentifier: Data, storageDirectoryAt storageURL: URL)
```

## Parameters

- `expiredSessionReports`: An array of expired session reports to delete.
- `appIdentifier`: The opaque identifier for the app.
- `storageURL`: The URL that points to the directory containing expired session reports.

## See Also

### Handling expired session reports

- [`pendingExpiredSessionReports(withAppIdentifier:storageDirectoryAt:)`](pendingexpiredsessionreports(withappidentifier_storagedirectoryat_)~4c83b8.md) — Returns the expired session reports for content key sessions created with the specified app identifier.
