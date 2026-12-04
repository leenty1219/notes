---
title: "isUserAuthenticationEnabled"
path: /documentation/swiftui/environmentvalues/isuserauthenticationenabled
url: https://developer.apple.com/documentation/swiftui/environmentvalues/isuserauthenticationenabled
kind: property
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# isUserAuthenticationEnabled

*Instance Property*

The current system user authentication enablement status.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
var isUserAuthenticationEnabled: Bool { get }
```

## Discussion

Use this value to determine whether the system will issue additional device-owner authentication challenges before revealing this piece of user interface from under a system-installed shield.

Your app can respond to changes in this value to take appropriate action, like installing or uninstalling a bespoke UI shield for sensitive content.
