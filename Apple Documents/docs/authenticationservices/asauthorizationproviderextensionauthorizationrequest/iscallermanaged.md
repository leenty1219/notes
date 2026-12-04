---
title: "isCallerManaged"
path: /documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/iscallermanaged
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/iscallermanaged
kind: property
module: Authentication Services
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# isCallerManaged

*Instance Property*

A Boolean value that indicates whether the app making the request is managed.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
var isCallerManaged: Bool { get }
```

## See Also

### Getting Context

- [`callerBundleIdentifier`](callerbundleidentifier.md) — The bundle ID of the app making the request.
- [`callerTeamIdentifier`](callerteamidentifier.md) — The team identifier of the app making the request.
- [`localizedCallerDisplayName`](localizedcallerdisplayname.md) — The localized display name of the app making the request.
- [`extensionData`](extensiondata.md) — Extension data from the Mobile Device Management (MDM) configuration.
