---
title: "CFURLPathStyle.cfurlhfsPathStyle"
path: /documentation/corefoundation/cfurlpathstyle/cfurlhfspathstyle
url: https://developer.apple.com/documentation/corefoundation/cfurlpathstyle/cfurlhfspathstyle
kind: case
module: Core Foundation
platforms: "iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 2.0+ (deprecated 7.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# CFURLPathStyle.cfurlhfsPathStyle

*Case*

Indicates a HFS style path name. Components are colon delimited. A leading colon indicates a relative path, otherwise the first path component denotes the volume.

**Availability:** iOS 2.0+ (deprecated 7.0), iPadOS 2.0+ (deprecated 7.0), Mac Catalyst 2.0+ (deprecated 7.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
case cfurlhfsPathStyle
```

## See Also

### Constants

- [`CFURLPathStyle.cfurlposixPathStyle`](cfurlposixpathstyle.md) — Indicates a POSIX style path name. Components are slash delimited. A leading slash indicates an absolute path; a trailing slash is not significant.
- [`CFURLPathStyle.cfurlWindowsPathStyle`](cfurlwindowspathstyle.md) — Indicates a Windows style path name.
