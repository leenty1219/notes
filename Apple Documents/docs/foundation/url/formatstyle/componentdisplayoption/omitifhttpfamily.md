---
title: "omitIfHTTPFamily"
path: /documentation/foundation/url/formatstyle/componentdisplayoption/omitifhttpfamily
url: https://developer.apple.com/documentation/foundation/url/formatstyle/componentdisplayoption/omitifhttpfamily
kind: property
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# omitIfHTTPFamily

*Type Property*

A display option that omits the component if the URL scheme is any flavor of HTTP.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static var omitIfHTTPFamily: URL.FormatStyle.ComponentDisplayOption { get }
```

## See Also

### Display options

- [`always`](always.md) — A display option that always displays the component.
- [`never`](never.md) — A display option that never displays the component.
- [`displayWhen(_:matches:)`](displaywhen(__matches_)~127e28.md) — Returns a display option that displays the component when a specified component meets the specified requirements.
- [`omitWhen(_:matches:)`](omitwhen(__matches_)~3b80c5.md) — Returns a display option that omits the component when a specified component meets the specified requirements.
- [`URL.FormatStyle.Component`](../component.md) — An enumeration of the components of a URL, for use in creating format style options that depend on a component’s value.
