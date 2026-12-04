---
title: "omitSpecificSubdomains(_:includeMultiLevelSubdomains:)"
path: /documentation/foundation/url/formatstyle/hostdisplayoption/omitspecificsubdomains(_:includemultilevelsubdomains:)
url: https://developer.apple.com/documentation/foundation/url/formatstyle/hostdisplayoption/omitspecificsubdomains(_:includemultilevelsubdomains:)
kind: method
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# omitSpecificSubdomains(_:includeMultiLevelSubdomains:)

*Type Method*

Returns a display option that omits the host component if it matches a set of subdomains.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static func omitSpecificSubdomains(_ subdomainsToOmit: Set<String> = Set(), includeMultiLevelSubdomains omitMultiLevelSubdomains: Bool = false) -> URL.FormatStyle.HostDisplayOption
```

## Parameters

- `subdomainsToOmit`: A set of subdomains to omit, such as `[”www”, “mobile”, “m”]`. Matching any member of this set omits the host from the formatted output.
- `omitMultiLevelSubdomains`: A Boolean value to manage display of multi-level subdomains. If `true`, format style omits additional subdomains if there are more than two in addition to the top-level domain (TLD). For example, when this value is `true`, `api.code.developer.example.com` becomes `developer.example.com`, because the TLD is `“com”`. By comparison, `api.code.developer.example.com.cn` has a TLD of `“com.cn”`, so it becomes `developer.example.com.cn`.

## Return Value

A display option that omits the host component if it matches a set of subdomains.

## See Also

### Display options

- [`always`](always.md) — A display option that always displays the host component.
- [`never`](never.md) — A display option that never displays the host component.
- [`omitIfHTTPFamily`](omitifhttpfamily.md) — A display option that omits the host component if the URL scheme is HTTP or HTTPS.
- [`displayWhen(_:matches:)`](displaywhen(__matches_)~127e28.md) — Returns a display option that displays the host component when a specified component matches against a set of requirement values.
- [`omitWhen(_:matches:)`](omitwhen(__matches_)~3b80c5.md) — Returns a display option that displays the host component when a specified component matches against a set of requirement values.
- [`omitSpecificSubdomains(_:includeMultiLevelSubdomains:when:matches:)`](omitspecificsubdomains(__includemultilevelsubdomains_when_matches_)~2adec0.md) — Returns a display option that omits the host component if it matches a set of subdomains and a specified component matches a set of requirements.
- [`URL.FormatStyle.Component`](../component.md) — An enumeration of the components of a URL, for use in creating format style options that depend on a component’s value.
