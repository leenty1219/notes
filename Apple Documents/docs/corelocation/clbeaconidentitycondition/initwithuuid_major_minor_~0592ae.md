---
title: "initWithUUID:major:minor:"
path: /documentation/corelocation/clbeaconidentitycondition/initwithuuid:major:minor:
url: https://developer.apple.com/documentation/corelocation/clbeaconidentitycondition/initwithuuid:major:minor:
kind: method
module: Core Location
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+"
---

# initWithUUID:major:minor:

*Instance Method*

Creates a new beacon identity condition with the identifier, and major and minor values you specify.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+

```occ
- (instancetype) initWithUUID:(NSUUID *) uuid major:(CLBeaconMajorValue) major minor:(CLBeaconMinorValue) minor;
```

## Parameters

- `uuid`: A [`UUID`](uuid.md) to use as the beacon’s identifier.
- `major`: A [`CLBeaconMajorValue`](../clbeaconmajorvalue.md) to use as the beacon’s major value.
- `minor`: A [`CLBeaconMinorValue`](../clbeaconminorvalue.md) to use as the beacon’s minor value.

## See Also

### Creating beacon identity conditions

- [`initWithUUID:`](initwithuuid_~cd41a9.md) — Creates a new beacon identity condition with the identifier you specify.
- [`initWithUUID:major:`](initwithuuid_major_~fe8354.md) — Creates a new beacon identity condition with the identifier and major value you specify.
