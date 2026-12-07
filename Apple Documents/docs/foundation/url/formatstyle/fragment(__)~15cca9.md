---
title: "fragment(_:)"
path: /documentation/foundation/url/formatstyle/fragment(_:)
url: https://developer.apple.com/documentation/foundation/url/formatstyle/fragment(_:)
kind: method
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# fragment(_:)

*Instance Method*

Modifies a format style to display a URL’s fragment component in accordance with the provided option.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
func fragment(_ strategy: URL.FormatStyle.ComponentDisplayOption = .never) -> URL.FormatStyle
```

## Parameters

- `strategy`: A component display option that indicates when, if ever, to display the fragment component.

## Return Value

A modified [`URL.FormatStyle`](../formatstyle.md) that incorporates the specified behavior.

## See Also

### Customizing style behavior

- [`scheme(_:)`](scheme(__)~f72276.md) — Modifies a format style to display a URL’s scheme component in accordance with the provided option.
- [`user(_:)`](user(__)~2d921e.md) — Modifies a format style to display a URL’s user component in accordance with the provided option.
- [`password(_:)`](password(__)~f4c3ce.md) — Modifies a format style to display a URL’s password component in accordance with the provided option.
- [`host(_:)`](host(__)~565a6d.md) — Modifies a format style to display a URL’s host component in accordance with the provided option.
- [`URL.FormatStyle.HostDisplayOption`](hostdisplayoption.md) — A type that indicates whether a formatted URL should include the host component.
- [`port(_:)`](port(__)~d87b0c.md) — Modifies a format style to display a URL’s port component in accordance with the provided option.
- [`path(_:)`](path(__)~c69818.md) — Modifies a format style to display a URL’s path component in accordance with the provided option.
- [`query(_:)`](query(__)~d49463.md) — Modifies a format style to display a URL’s query component in accordance with the provided option.
- [`URL.FormatStyle.ComponentDisplayOption`](componentdisplayoption.md) — A type that indicates whether a formatted URL should include a component.
