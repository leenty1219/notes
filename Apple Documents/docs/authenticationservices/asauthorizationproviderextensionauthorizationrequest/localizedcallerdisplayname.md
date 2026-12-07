---
title: "localizedCallerDisplayName"
path: /documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/localizedcallerdisplayname
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/localizedcallerdisplayname
kind: property
module: Authentication Services
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# localizedCallerDisplayName

*Instance Property*

The localized display name of the app making the request.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
var localizedCallerDisplayName: String { get }
```

## See Also

### Getting Context

- [`callerBundleIdentifier`](callerbundleidentifier.md) — The bundle ID of the app making the request.
- [`callerTeamIdentifier`](callerteamidentifier.md) — The team identifier of the app making the request.
- [`isCallerManaged`](iscallermanaged.md) — A Boolean value that indicates whether the app making the request is managed.
- [`extensionData`](extensiondata.md) — Extension data from the Mobile Device Management (MDM) configuration.
