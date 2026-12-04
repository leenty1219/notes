---
title: "omitWhen(_:matches:)"
path: /documentation/foundation/url/formatstyle/componentdisplayoption/omitwhen(_:matches:)
url: https://developer.apple.com/documentation/foundation/url/formatstyle/componentdisplayoption/omitwhen(_:matches:)
kind: method
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# omitWhen(_:matches:)

*Type Method*

Returns a display option that omits the component when a specified component meets the specified requirements.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static func omitWhen(_ component: URL.FormatStyle.Component, matches requirements: Set<String>) -> URL.FormatStyle.ComponentDisplayOption
```

## Parameters

- `component`: A component to compare. This may or may not be the component the strategy modifies. For example, a display option for the password might match against known values for the user.
- `requirements`: A set of string values to match against. Matching any member of the set informs the format style to omit the component.

## Return Value

A display option that omits the component when a specified component meets the specified requirements.

## See Also

### Display options

- [`always`](always.md) — A display option that always displays the component.
- [`never`](never.md) — A display option that never displays the component.
- [`omitIfHTTPFamily`](omitifhttpfamily.md) — A display option that omits the component if the URL scheme is any flavor of HTTP.
- [`displayWhen(_:matches:)`](displaywhen(__matches_)~127e28.md) — Returns a display option that displays the component when a specified component meets the specified requirements.
- [`URL.FormatStyle.Component`](../component.md) — An enumeration of the components of a URL, for use in creating format style options that depend on a component’s value.
