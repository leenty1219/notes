---
title: "recordIdentifier"
path: /documentation/authenticationservices/ascredentialidentity/recordidentifier
url: https://developer.apple.com/documentation/authenticationservices/ascredentialidentity/recordidentifier
kind: property
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# recordIdentifier

*Instance Property*

A string used to correlate this identity to a record in your app’s own database.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
var recordIdentifier: String? { get }
```

## See Also

### Distinguishing identities

- [`serviceIdentifier`](serviceidentifier.md) — An identifier that helps the system know with which apps or websites to associate this credential.
