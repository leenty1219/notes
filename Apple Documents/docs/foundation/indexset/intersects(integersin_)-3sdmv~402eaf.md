---
title: "intersects(integersIn:)"
path: /documentation/foundation/indexset/intersects(integersin:)-3sdmv
url: https://developer.apple.com/documentation/foundation/indexset/intersects(integersin:)-3sdmv
kind: method
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# intersects(integersIn:)

*Instance Method*

Returns `true` if `self` intersects any of the integers in `range`.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func intersects(integersIn range: Range<IndexSet.Element>) -> Bool
```

## See Also

### Testing Set Membership

- [`contains(_:)`](contains(__)~6f3567.md) — Returns `true` if `self` contains `integer`.
- [`contains(integersIn:)`](contains(integersin_)-9frtv~c39212.md) — Returns `true` if `self` contains all of the integers in `indexSet`.
- [`contains(integersIn:)`](contains(integersin_)-sma8~15fb03.md) — Returns `true` if `self` contains all of the integers in `range`.
