---
title: "recordIdentifier"
path: /documentation/authenticationservices/aspasswordcredentialidentity/recordidentifier
url: https://developer.apple.com/documentation/authenticationservices/aspasswordcredentialidentity/recordidentifier
kind: property
module: Authentication Services
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# recordIdentifier

*Instance Property*

A string used to correlate this identity to a record in your app’s own database.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
var recordIdentifier: String? { get }
```

## See Also

### Distinguishing identities

- [`serviceIdentifier`](serviceidentifier.md) — An identifier that helps the system know with which apps or websites to associate this credential.
