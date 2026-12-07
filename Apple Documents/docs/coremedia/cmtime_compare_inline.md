---
title: "CMTIME_COMPARE_INLINE"
path: /documentation/coremedia/cmtime_compare_inline
url: https://developer.apple.com/documentation/coremedia/cmtime_compare_inline
kind: macro
module: Core Media
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CMTIME_COMPARE_INLINE

*Macro*

Returns a Boolean value that indicates whether the specified comparison is true.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
#define CMTIME_COMPARE_INLINE(time1, comparator, time2)
```

## Discussion

The following code demonstrates how to use this macro to determine if the first time is less than or equal to the second time:

```objc
CMTIME_COMPARE_INLINE(time1, <=, time2)
```

## See Also

### Comparing Times

- [`CMTimeCompare(_:_:)`](cmtimecompare(____)~5d9fa5.md) — Returns the numerical relationship of two times.
- [`CMTimeMaximum(_:_:)`](cmtimemaximum(____)~0a3a23.md) — Returns the greater of two time values.
- [`CMTimeMinimum(_:_:)`](cmtimeminimum(____)~15c999.md) — Returns the lesser of two time values.
