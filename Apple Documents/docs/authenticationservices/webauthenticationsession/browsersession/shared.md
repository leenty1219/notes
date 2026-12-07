---
title: "shared"
path: /documentation/authenticationservices/webauthenticationsession/browsersession/shared
url: https://developer.apple.com/documentation/authenticationservices/webauthenticationsession/browsersession/shared
kind: property
module: AuthenticationServices
platforms: "iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+"
---

# shared

*Type Property*

A session that can share cookies and other browsing data with a person’s normal browser session.

**Availability:** iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+

```swift
static var shared: WebAuthenticationSession.BrowserSession { get }
```

## See Also

### Behaviors

- [`ephemeral`](ephemeral.md) — A session that doesn’t share cookies or other browsing data with a person’s normal browser session.
