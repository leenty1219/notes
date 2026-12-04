---
title: "Locale Calendar Identifiers"
path: /documentation/corefoundation/locale-calendar-identifiers
url: https://developer.apple.com/documentation/corefoundation/locale-calendar-identifiers
kind: collectionGroup
module: Core Foundation
---

# Locale Calendar Identifiers

*API Collection*

Predefined locale keys used to get calendar values—values for `kCFLocaleCalendarIdentifier`.

## Overview

Locale objects use key-value pairs to store property values. Use the [`CFLocaleGetValue(_:_:)`](cflocalegetvalue(____)~e28f38.md) function to get the value of a specific property listed above.

## Topics

### Constants

- [`gregorianCalendar`](cfcalendaridentifier/gregoriancalendar.md) — The name of the calendar currently supported by the [`calendarName`](cfdateformatterkey/calendarname.md) property.
- [`buddhistCalendar`](cfcalendaridentifier/buddhistcalendar.md) — Specifies the Buddhist calendar.
- [`chineseCalendar`](cfcalendaridentifier/chinesecalendar.md) — Specifies the Chinese calendar.
- [`hebrewCalendar`](cfcalendaridentifier/hebrewcalendar.md) — Specifies the Hebrew calendar.
- [`islamicCalendar`](cfcalendaridentifier/islamiccalendar.md) — Specifies the Islamic calendar.
- [`islamicCivilCalendar`](cfcalendaridentifier/islamiccivilcalendar.md) — Specifies the Islamic tabular calendar with Friday (civil) origin.
- [`islamicTabularCalendar`](cfcalendaridentifier/islamictabularcalendar.md) — Specifies the Islamic tabular calendar with Thursday (astronomical) origin.
- [`islamicUmmAlQuraCalendar`](cfcalendaridentifier/islamicummalquracalendar.md) — Specifies the Islamic Umm Al Qura calendar.
- [`japaneseCalendar`](cfcalendaridentifier/japanesecalendar.md) — Specifies the Japanese calendar.
- [`republicOfChinaCalendar`](cfcalendaridentifier/republicofchinacalendar.md) — Specifies the calendar for the Republic of China.
- [`persianCalendar`](cfcalendaridentifier/persiancalendar.md) — Specifies the Persian calendar.
- [`indianCalendar`](cfcalendaridentifier/indiancalendar.md) — Specifies the Indian calendar.
- [`cfiso8601Calendar`](cfcalendaridentifier/cfiso8601calendar.md) — Specifies the ISO 8601 calendar.

## See Also

### Constants

- [`CFLocaleLanguageDirection`](cflocalelanguagedirection.md) — These constants describe the text direction for a language. They are returned by the functions [`CFLocaleGetLanguageCharacterDirection(_:)`](cflocalegetlanguagecharacterdirection(__)~aabd56.md) and [`CFLocaleGetLanguageLineDirection(_:)`...
- [Locale Property Keys](locale-property-keys.md) — Predefined locale keys used to get property values.
- [Locale Change Notification](locale-change-notification.md) — Identifier for notification sent if the current locale changes.
