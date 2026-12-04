---
title: "pendingExpiredSessionReports(withAppIdentifier:storageDirectoryAt:)"
path: /documentation/avfoundation/avcontentkeysession/pendingexpiredsessionreports(withappidentifier:storagedirectoryat:)
url: https://developer.apple.com/documentation/avfoundation/avcontentkeysession/pendingexpiredsessionreports(withappidentifier:storagedirectoryat:)
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# pendingExpiredSessionReports(withAppIdentifier:storageDirectoryAt:)

*Type Method*

Returns the expired session reports for content key sessions created with the specified app identifier.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class func pendingExpiredSessionReports(withAppIdentifier appIdentifier: Data, storageDirectoryAt storageURL: URL) -> [Data]
```

## Parameters

- `appIdentifier`: The opaque identifier for the app.
- `storageURL`: The URL that points to the directory containing expired session reports.

## Return Value

Returns an array of expired session reports.

## Discussion

The system only returns expired session reports. It doesn’t include reports for active sessions.

## See Also

### Handling expired session reports

- [`removePendingExpiredSessionReports(_:withAppIdentifier:storageDirectoryAt:)`](removependingexpiredsessionreports(__withappidentifier_storagedirectoryat_)~499077.md) — Removes expired session reports from storage.
