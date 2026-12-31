use crate::Locale;

/// A text of a component. Each one is described with its English version.
///
/// `%1$s` and the like are places for values, which [`Locale::format`] fills in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[rustfmt::skip]
pub enum Label {
    /// "Back"
    Back,
    /// "Collapse bottom sheet"
    BottomSheetCollapseDescription,
    /// "Dismiss bottom sheet"
    BottomSheetDismissDescription,
    /// "Drag handle"
    BottomSheetDragHandleDescription,
    /// "Expand bottom sheet"
    BottomSheetExpandDescription,
    /// "Bottom Sheet"
    BottomSheetPaneTitle,
    /// "More options"
    ButtonGroupMoreOptions,
    /// "Cancel"
    Cancel,
    /// "Close navigation menu"
    CloseDrawer,
    /// "Close sheet"
    CloseSheet,
    /// "Copy"
    Copy,
    /// "Cut"
    Cut,
    /// "Entered date"
    DateInputHeadline,
    /// "Entered date: %1$s"
    DateInputHeadlineDescription,
    /// "Date does not match expected pattern: %1$s"
    DateInputInvalidForPattern,
    /// "Date not allowed: %1$s"
    DateInputInvalidNotAllowed,
    /// "Date out of expected year range %1$s - %2$s"
    DateInputInvalidYearRange,
    /// "Date"
    DateInputLabel,
    /// "None"
    DateInputNoInputDescription,
    /// "Select date"
    DateInputTitle,
    /// "Selected date"
    DatePickerHeadline,
    /// "Current selection: %1$s"
    DatePickerHeadlineDescription,
    /// "Navigate to year %1$s"
    DatePickerNavigateToYearDescription,
    /// "None"
    DatePickerNoSelectionDescription,
    /// "Scroll to show earlier years"
    DatePickerScrollToEarlierYears,
    /// "Scroll to show later years"
    DatePickerScrollToLaterYears,
    /// "Switch to calendar input mode"
    DatePickerSwitchToCalendarMode,
    /// "Activate to change month and date"
    DatePickerSwitchToDaySelection,
    /// "Switch to text input mode"
    DatePickerSwitchToInputMode,
    /// "Change to next month"
    DatePickerSwitchToNextMonth,
    /// "Change to previous month"
    DatePickerSwitchToPreviousMonth,
    /// "Activate to change the year"
    DatePickerSwitchToYearSelection,
    /// "Select date"
    DatePickerTitle,
    /// "Today"
    DatePickerTodayDescription,
    /// "Year picker visible"
    DatePickerYearPickerPaneTitle,
    /// "Invalid date range input"
    DateRangeInputInvalidRangeInput,
    /// "Enter dates"
    DateRangeInputTitle,
    /// "In range"
    DateRangePickerDayInRange,
    /// "End date"
    DateRangePickerEndHeadline,
    /// "Scroll to show the next month"
    DateRangePickerScrollToNextMonth,
    /// "Scroll to show the previous month"
    DateRangePickerScrollToPreviousMonth,
    /// "Start date"
    DateRangePickerStartHeadline,
    /// "Select dates"
    DateRangePickerTitle,
    /// "Invalid input"
    DefaultErrorMessage,
    /// "Dialog"
    Dialog,
    /// "Dropdown menu"
    DropdownMenu,
    /// "Collapsed"
    DropdownMenuCollapsed,
    /// "Expanded"
    DropdownMenuExpanded,
    /// "Toggle dropdown menu"
    DropdownMenuToggle,
    /// "Collapse toolbar"
    FloatingToolbarCollapse,
    /// "Expand toolbar"
    FloatingToolbarExpand,
    /// "More options"
    FloatingToolbarMoreOptions,
    /// "In progress"
    InProgress,
    /// "Partially checked"
    Indeterminate,
    /// "Navigation menu"
    NavigationMenu,
    /// "Not selected"
    NotSelected,
    /// "OK"
    Ok,
    /// "collapse"
    PaneCollapse,
    /// "collapsed"
    PaneCollapsed,
    /// "Pane expansion drag handle"
    PaneDragHandle,
    /// "expand"
    PaneExpand,
    /// "partially expand"
    PaneExpandPartially,
    /// "expanded"
    PaneExpanded,
    /// "partially expanded"
    PanePartiallyExpanded,
    /// "Paste"
    Paste,
    /// "Range end"
    RangeEnd,
    /// "Range start"
    RangeStart,
    /// "Search"
    SearchBarSearch,
    /// "Select all"
    SelectAll,
    /// "Selected"
    Selected,
    /// "Dismiss"
    SnackbarDismiss,
    /// "Alert"
    SnackbarPaneTitle,
    /// "Empty"
    StateEmpty,
    /// "Off"
    StateOff,
    /// "On"
    StateOn,
    /// "Suggestions below"
    SuggestionsAvailable,
    /// "%1$d percent."
    TemplatePercent,
    /// "Enter Time"
    TimeInputDialogTitle,
    /// "AM"
    TimePickerAm,
    /// "Select Time"
    TimePickerDialogTitle,
    /// "Hour"
    TimePickerHour,
    /// "%1$d hours"
    TimePickerHour24hSuffix,
    /// "Hour must be 1–12"
    TimePickerHourError,
    /// "Hour must be 0–23"
    TimePickerHourError24h,
    /// "Select hour"
    TimePickerHourSelection,
    /// "%1$d o'clock"
    TimePickerHourSuffix,
    /// "for hour"
    TimePickerHourTextField,
    /// "Minute"
    TimePickerMinute,
    /// "Minute must be 0–59"
    TimePickerMinuteError,
    /// "Select minutes"
    TimePickerMinuteSelection,
    /// "%1$d minutes"
    TimePickerMinuteSuffix,
    /// "for minutes"
    TimePickerMinuteTextField,
    /// "Select AM or PM"
    TimePickerPeriodToggleDescription,
    /// "PM"
    TimePickerPm,
    /// "Switch to text input mode"
    TimePickerToggleKeyboard,
    /// "Switch to scroll mode"
    TimePickerToggleScroll,
    /// "Switch to clock mode"
    TimePickerToggleTouch,
    /// "Select Time"
    TimeScrollDialogTitle,
    /// "Show tooltip"
    TooltipLongPressLabel,
    /// "Tooltip"
    TooltipPaneDescription,
    /// "Close rail"
    WideNavigationRailCloseRail,
    /// "Navigation rail"
    WideNavigationRailPaneTitle,
}

/// English, `en`.
#[rustfmt::skip]
pub static EN: Locale = Locale::read(include_str!("../languages/en.txt"));

/// Afrikaans, `af`.
#[rustfmt::skip]
pub static AF: Locale = Locale::read(include_str!("../languages/af.txt"));

/// Amharic, `am`.
#[rustfmt::skip]
pub static AM: Locale = Locale::read(include_str!("../languages/am.txt"));

/// Arabic, `ar`.
#[rustfmt::skip]
pub static AR: Locale = Locale::read(include_str!("../languages/ar.txt"));

/// Assamese, `as`.
#[rustfmt::skip]
pub static AS: Locale = Locale::read(include_str!("../languages/as.txt"));

/// Azerbaijani, `az`.
#[rustfmt::skip]
pub static AZ: Locale = Locale::read(include_str!("../languages/az.txt"));

/// Serbian (Latin), `sr-Latn`.
#[rustfmt::skip]
pub static SR_LATN: Locale = Locale::read(include_str!("../languages/sr-Latn.txt"));

/// Belarusian, `be`.
#[rustfmt::skip]
pub static BE: Locale = Locale::read(include_str!("../languages/be.txt"));

/// Bulgarian, `bg`.
#[rustfmt::skip]
pub static BG: Locale = Locale::read(include_str!("../languages/bg.txt"));

/// Bangla, `bn`.
#[rustfmt::skip]
pub static BN: Locale = Locale::read(include_str!("../languages/bn.txt"));

/// Bosnian, `bs`.
#[rustfmt::skip]
pub static BS: Locale = Locale::read(include_str!("../languages/bs.txt"));

/// Catalan, `ca`.
#[rustfmt::skip]
pub static CA: Locale = Locale::read(include_str!("../languages/ca.txt"));

/// Czech, `cs`.
#[rustfmt::skip]
pub static CS: Locale = Locale::read(include_str!("../languages/cs.txt"));

/// Danish, `da`.
#[rustfmt::skip]
pub static DA: Locale = Locale::read(include_str!("../languages/da.txt"));

/// German, `de`.
#[rustfmt::skip]
pub static DE: Locale = Locale::read(include_str!("../languages/de.txt"));

/// Greek, `el`.
#[rustfmt::skip]
pub static EL: Locale = Locale::read(include_str!("../languages/el.txt"));

/// English (Australia), `en-AU`.
#[rustfmt::skip]
pub static EN_AU: Locale = Locale::read(include_str!("../languages/en-AU.txt"));

/// English (Canada), `en-CA`.
#[rustfmt::skip]
pub static EN_CA: Locale = Locale::read(include_str!("../languages/en-CA.txt"));

/// English (United Kingdom), `en-GB`.
#[rustfmt::skip]
pub static EN_GB: Locale = Locale::read(include_str!("../languages/en-GB.txt"));

/// English (India), `en-IN`.
#[rustfmt::skip]
pub static EN_IN: Locale = Locale::read(include_str!("../languages/en-IN.txt"));

/// Spanish, `es`.
#[rustfmt::skip]
pub static ES: Locale = Locale::read(include_str!("../languages/es.txt"));

/// Spanish (United States), `es-US`.
#[rustfmt::skip]
pub static ES_US: Locale = Locale::read(include_str!("../languages/es-US.txt"));

/// Estonian, `et`.
#[rustfmt::skip]
pub static ET: Locale = Locale::read(include_str!("../languages/et.txt"));

/// Basque, `eu`.
#[rustfmt::skip]
pub static EU: Locale = Locale::read(include_str!("../languages/eu.txt"));

/// Persian, `fa`.
#[rustfmt::skip]
pub static FA: Locale = Locale::read(include_str!("../languages/fa.txt"));

/// Finnish, `fi`.
#[rustfmt::skip]
pub static FI: Locale = Locale::read(include_str!("../languages/fi.txt"));

/// French, `fr`.
#[rustfmt::skip]
pub static FR: Locale = Locale::read(include_str!("../languages/fr.txt"));

/// French (Canada), `fr-CA`.
#[rustfmt::skip]
pub static FR_CA: Locale = Locale::read(include_str!("../languages/fr-CA.txt"));

/// Galician, `gl`.
#[rustfmt::skip]
pub static GL: Locale = Locale::read(include_str!("../languages/gl.txt"));

/// Gujarati, `gu`.
#[rustfmt::skip]
pub static GU: Locale = Locale::read(include_str!("../languages/gu.txt"));

/// Hindi, `hi`.
#[rustfmt::skip]
pub static HI: Locale = Locale::read(include_str!("../languages/hi.txt"));

/// Croatian, `hr`.
#[rustfmt::skip]
pub static HR: Locale = Locale::read(include_str!("../languages/hr.txt"));

/// Hungarian, `hu`.
#[rustfmt::skip]
pub static HU: Locale = Locale::read(include_str!("../languages/hu.txt"));

/// Armenian, `hy`.
#[rustfmt::skip]
pub static HY: Locale = Locale::read(include_str!("../languages/hy.txt"));

/// Indonesian, `id`.
#[rustfmt::skip]
pub static ID: Locale = Locale::read(include_str!("../languages/id.txt"));

/// Icelandic, `is`.
#[rustfmt::skip]
pub static IS: Locale = Locale::read(include_str!("../languages/is.txt"));

/// Italian, `it`.
#[rustfmt::skip]
pub static IT: Locale = Locale::read(include_str!("../languages/it.txt"));

/// Hebrew, `he`.
#[rustfmt::skip]
pub static HE: Locale = Locale::read(include_str!("../languages/he.txt"));

/// Japanese, `ja`.
#[rustfmt::skip]
pub static JA: Locale = Locale::read(include_str!("../languages/ja.txt"));

/// Georgian, `ka`.
#[rustfmt::skip]
pub static KA: Locale = Locale::read(include_str!("../languages/ka.txt"));

/// Kazakh, `kk`.
#[rustfmt::skip]
pub static KK: Locale = Locale::read(include_str!("../languages/kk.txt"));

/// Khmer, `km`.
#[rustfmt::skip]
pub static KM: Locale = Locale::read(include_str!("../languages/km.txt"));

/// Kannada, `kn`.
#[rustfmt::skip]
pub static KN: Locale = Locale::read(include_str!("../languages/kn.txt"));

/// Korean, `ko`.
#[rustfmt::skip]
pub static KO: Locale = Locale::read(include_str!("../languages/ko.txt"));

/// Kyrgyz, `ky`.
#[rustfmt::skip]
pub static KY: Locale = Locale::read(include_str!("../languages/ky.txt"));

/// Lao, `lo`.
#[rustfmt::skip]
pub static LO: Locale = Locale::read(include_str!("../languages/lo.txt"));

/// Lithuanian, `lt`.
#[rustfmt::skip]
pub static LT: Locale = Locale::read(include_str!("../languages/lt.txt"));

/// Latvian, `lv`.
#[rustfmt::skip]
pub static LV: Locale = Locale::read(include_str!("../languages/lv.txt"));

/// Macedonian, `mk`.
#[rustfmt::skip]
pub static MK: Locale = Locale::read(include_str!("../languages/mk.txt"));

/// Malayalam, `ml`.
#[rustfmt::skip]
pub static ML: Locale = Locale::read(include_str!("../languages/ml.txt"));

/// Mongolian, `mn`.
#[rustfmt::skip]
pub static MN: Locale = Locale::read(include_str!("../languages/mn.txt"));

/// Marathi, `mr`.
#[rustfmt::skip]
pub static MR: Locale = Locale::read(include_str!("../languages/mr.txt"));

/// Malay, `ms`.
#[rustfmt::skip]
pub static MS: Locale = Locale::read(include_str!("../languages/ms.txt"));

/// Burmese, `my`.
#[rustfmt::skip]
pub static MY: Locale = Locale::read(include_str!("../languages/my.txt"));

/// Norwegian, `no`.
#[rustfmt::skip]
pub static NO: Locale = Locale::read(include_str!("../languages/no.txt"));

/// Nepali, `ne`.
#[rustfmt::skip]
pub static NE: Locale = Locale::read(include_str!("../languages/ne.txt"));

/// Dutch, `nl`.
#[rustfmt::skip]
pub static NL: Locale = Locale::read(include_str!("../languages/nl.txt"));

/// Odia, `or`.
#[rustfmt::skip]
pub static OR: Locale = Locale::read(include_str!("../languages/or.txt"));

/// Punjabi, `pa`.
#[rustfmt::skip]
pub static PA: Locale = Locale::read(include_str!("../languages/pa.txt"));

/// Polish, `pl`.
#[rustfmt::skip]
pub static PL: Locale = Locale::read(include_str!("../languages/pl.txt"));

/// Portuguese (Brazil), `pt`.
#[rustfmt::skip]
pub static PT: Locale = Locale::read(include_str!("../languages/pt.txt"));

/// Portuguese (Portugal), `pt-PT`.
#[rustfmt::skip]
pub static PT_PT: Locale = Locale::read(include_str!("../languages/pt-PT.txt"));

/// Romanian, `ro`.
#[rustfmt::skip]
pub static RO: Locale = Locale::read(include_str!("../languages/ro.txt"));

/// Russian, `ru`.
#[rustfmt::skip]
pub static RU: Locale = Locale::read(include_str!("../languages/ru.txt"));

/// Sinhala, `si`.
#[rustfmt::skip]
pub static SI: Locale = Locale::read(include_str!("../languages/si.txt"));

/// Slovak, `sk`.
#[rustfmt::skip]
pub static SK: Locale = Locale::read(include_str!("../languages/sk.txt"));

/// Slovenian, `sl`.
#[rustfmt::skip]
pub static SL: Locale = Locale::read(include_str!("../languages/sl.txt"));

/// Albanian, `sq`.
#[rustfmt::skip]
pub static SQ: Locale = Locale::read(include_str!("../languages/sq.txt"));

/// Serbian (Cyrillic), `sr`.
#[rustfmt::skip]
pub static SR: Locale = Locale::read(include_str!("../languages/sr.txt"));

/// Swedish, `sv`.
#[rustfmt::skip]
pub static SV: Locale = Locale::read(include_str!("../languages/sv.txt"));

/// Swahili, `sw`.
#[rustfmt::skip]
pub static SW: Locale = Locale::read(include_str!("../languages/sw.txt"));

/// Tamil, `ta`.
#[rustfmt::skip]
pub static TA: Locale = Locale::read(include_str!("../languages/ta.txt"));

/// Telugu, `te`.
#[rustfmt::skip]
pub static TE: Locale = Locale::read(include_str!("../languages/te.txt"));

/// Thai, `th`.
#[rustfmt::skip]
pub static TH: Locale = Locale::read(include_str!("../languages/th.txt"));

/// Filipino, `fil`.
#[rustfmt::skip]
pub static FIL: Locale = Locale::read(include_str!("../languages/fil.txt"));

/// Turkish, `tr`.
#[rustfmt::skip]
pub static TR: Locale = Locale::read(include_str!("../languages/tr.txt"));

/// Ukrainian, `uk`.
#[rustfmt::skip]
pub static UK: Locale = Locale::read(include_str!("../languages/uk.txt"));

/// Urdu, `ur`.
#[rustfmt::skip]
pub static UR: Locale = Locale::read(include_str!("../languages/ur.txt"));

/// Uzbek, `uz`.
#[rustfmt::skip]
pub static UZ: Locale = Locale::read(include_str!("../languages/uz.txt"));

/// Vietnamese, `vi`.
#[rustfmt::skip]
pub static VI: Locale = Locale::read(include_str!("../languages/vi.txt"));

/// Chinese (simplified), `zh`.
#[rustfmt::skip]
pub static ZH: Locale = Locale::read(include_str!("../languages/zh.txt"));

/// Chinese (Hong Kong), `zh-Hant-HK`.
#[rustfmt::skip]
pub static ZH_HANT_HK: Locale = Locale::read(include_str!("../languages/zh-Hant-HK.txt"));

/// Chinese (traditional), `zh-Hant`.
#[rustfmt::skip]
pub static ZH_HANT: Locale = Locale::read(include_str!("../languages/zh-Hant.txt"));

/// Zulu, `zu`.
#[rustfmt::skip]
pub static ZU: Locale = Locale::read(include_str!("../languages/zu.txt"));

pub(crate) const LABELS: usize = 102;

#[rustfmt::skip]
pub(crate) static LANGUAGES: [(&str, &str); 84] = [
    ("en", include_str!("../languages/en.txt")),
    ("af", include_str!("../languages/af.txt")),
    ("am", include_str!("../languages/am.txt")),
    ("ar", include_str!("../languages/ar.txt")),
    ("as", include_str!("../languages/as.txt")),
    ("az", include_str!("../languages/az.txt")),
    ("sr-Latn", include_str!("../languages/sr-Latn.txt")),
    ("be", include_str!("../languages/be.txt")),
    ("bg", include_str!("../languages/bg.txt")),
    ("bn", include_str!("../languages/bn.txt")),
    ("bs", include_str!("../languages/bs.txt")),
    ("ca", include_str!("../languages/ca.txt")),
    ("cs", include_str!("../languages/cs.txt")),
    ("da", include_str!("../languages/da.txt")),
    ("de", include_str!("../languages/de.txt")),
    ("el", include_str!("../languages/el.txt")),
    ("en-AU", include_str!("../languages/en-AU.txt")),
    ("en-CA", include_str!("../languages/en-CA.txt")),
    ("en-GB", include_str!("../languages/en-GB.txt")),
    ("en-IN", include_str!("../languages/en-IN.txt")),
    ("es", include_str!("../languages/es.txt")),
    ("es-US", include_str!("../languages/es-US.txt")),
    ("et", include_str!("../languages/et.txt")),
    ("eu", include_str!("../languages/eu.txt")),
    ("fa", include_str!("../languages/fa.txt")),
    ("fi", include_str!("../languages/fi.txt")),
    ("fr", include_str!("../languages/fr.txt")),
    ("fr-CA", include_str!("../languages/fr-CA.txt")),
    ("gl", include_str!("../languages/gl.txt")),
    ("gu", include_str!("../languages/gu.txt")),
    ("hi", include_str!("../languages/hi.txt")),
    ("hr", include_str!("../languages/hr.txt")),
    ("hu", include_str!("../languages/hu.txt")),
    ("hy", include_str!("../languages/hy.txt")),
    ("id", include_str!("../languages/id.txt")),
    ("is", include_str!("../languages/is.txt")),
    ("it", include_str!("../languages/it.txt")),
    ("he", include_str!("../languages/he.txt")),
    ("ja", include_str!("../languages/ja.txt")),
    ("ka", include_str!("../languages/ka.txt")),
    ("kk", include_str!("../languages/kk.txt")),
    ("km", include_str!("../languages/km.txt")),
    ("kn", include_str!("../languages/kn.txt")),
    ("ko", include_str!("../languages/ko.txt")),
    ("ky", include_str!("../languages/ky.txt")),
    ("lo", include_str!("../languages/lo.txt")),
    ("lt", include_str!("../languages/lt.txt")),
    ("lv", include_str!("../languages/lv.txt")),
    ("mk", include_str!("../languages/mk.txt")),
    ("ml", include_str!("../languages/ml.txt")),
    ("mn", include_str!("../languages/mn.txt")),
    ("mr", include_str!("../languages/mr.txt")),
    ("ms", include_str!("../languages/ms.txt")),
    ("my", include_str!("../languages/my.txt")),
    ("no", include_str!("../languages/no.txt")),
    ("ne", include_str!("../languages/ne.txt")),
    ("nl", include_str!("../languages/nl.txt")),
    ("or", include_str!("../languages/or.txt")),
    ("pa", include_str!("../languages/pa.txt")),
    ("pl", include_str!("../languages/pl.txt")),
    ("pt", include_str!("../languages/pt.txt")),
    ("pt-PT", include_str!("../languages/pt-PT.txt")),
    ("ro", include_str!("../languages/ro.txt")),
    ("ru", include_str!("../languages/ru.txt")),
    ("si", include_str!("../languages/si.txt")),
    ("sk", include_str!("../languages/sk.txt")),
    ("sl", include_str!("../languages/sl.txt")),
    ("sq", include_str!("../languages/sq.txt")),
    ("sr", include_str!("../languages/sr.txt")),
    ("sv", include_str!("../languages/sv.txt")),
    ("sw", include_str!("../languages/sw.txt")),
    ("ta", include_str!("../languages/ta.txt")),
    ("te", include_str!("../languages/te.txt")),
    ("th", include_str!("../languages/th.txt")),
    ("fil", include_str!("../languages/fil.txt")),
    ("tr", include_str!("../languages/tr.txt")),
    ("uk", include_str!("../languages/uk.txt")),
    ("ur", include_str!("../languages/ur.txt")),
    ("uz", include_str!("../languages/uz.txt")),
    ("vi", include_str!("../languages/vi.txt")),
    ("zh", include_str!("../languages/zh.txt")),
    ("zh-Hant-HK", include_str!("../languages/zh-Hant-HK.txt")),
    ("zh-Hant", include_str!("../languages/zh-Hant.txt")),
    ("zu", include_str!("../languages/zu.txt")),
];
