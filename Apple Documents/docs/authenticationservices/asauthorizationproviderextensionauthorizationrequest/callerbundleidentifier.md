---
title: "callerBundleIdentifier"
path: /documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/callerbundleidentifier
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionauthorizationrequest/callerbundleidentifier
kind: property
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+"
---

# callerBundleIdentifier

*Instance Property*

The bundle ID of the app making the request.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, visionOS 1.0+

```swift
var callerBundleIdentifier: String { get }
```

## See Also

### Getting Context

- [`callerTeamIdentifier`](callerteamidentifier.md) — The team identifier of the app making the request.
- [`localizedCallerDisplayName`](localizedcallerdisplayname.md) — The localized display name of the app making the request.
- [`isCallerManaged`](iscallermanaged.md) — A Boolean value that indicates whether the app making the request is managed.
- [`extensionData`](extensiondata.md) — Extension data from the Mobile Device Management (MDM) configuration.
