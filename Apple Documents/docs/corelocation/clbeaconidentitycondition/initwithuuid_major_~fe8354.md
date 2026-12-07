---
title: "initWithUUID:major:"
path: /documentation/corelocation/clbeaconidentitycondition/initwithuuid:major:
url: https://developer.apple.com/documentation/corelocation/clbeaconidentitycondition/initwithuuid:major:
kind: method
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+"
---

# initWithUUID:major:

*Instance Method*

Creates a new beacon identity condition with the identifier and major value you specify.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+

```occ
- (instancetype) initWithUUID:(NSUUID *) uuid major:(CLBeaconMajorValue) major;
```

## Parameters

- `uuid`: A [`UUID`](uuid.md) to use as the beacon’s identifier.
- `major`: A [`CLBeaconMajorValue`](../clbeaconmajorvalue.md) to use as the beacon’s major value.

## See Also

### Creating beacon identity conditions

- [`initWithUUID:`](initwithuuid_~cd41a9.md) — Creates a new beacon identity condition with the identifier you specify.
- [`initWithUUID:major:minor:`](initwithuuid_major_minor_~0592ae.md) — Creates a new beacon identity condition with the identifier, and major and minor values you specify.
