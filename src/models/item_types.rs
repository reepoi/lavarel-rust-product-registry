use laravel::Enum;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum AreaUnit {
    #[serde(rename = "acre")]
    Acre,
    #[serde(rename = "ha")]
    Hectare,
    #[serde(rename = "sqft")]
    SquareFoot,
    #[serde(rename = "sqkm")]
    SquareKilometre,
    #[serde(rename = "sqm")]
    SquareMetre,
    #[serde(rename = "sqmi")]
    SquareMile,
    #[serde(rename = "sqyd")]
    SquareYard,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum DecimalPercentUnit {
    #[serde(rename = "decimal_percent")]
    DecimalPercent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum DurationUnit {
    #[serde(rename = "D")]
    Day,
    #[serde(rename = "H")]
    Hour,
    #[serde(rename = "M")]
    Month,
    #[serde(rename = "MM")]
    Minute,
    #[serde(rename = "Q")]
    Quarter,
    #[serde(rename = "S")]
    Second,
    #[serde(rename = "WK")]
    Week,
    #[serde(rename = "Y")]
    Year,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum ElectricCurrentUnit {
    #[serde(rename = "A")]
    Ampere,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum ElectricalEnergyUnit {
    #[serde(rename = "MWh")]
    MegawattHour,
    #[serde(rename = "Wh")]
    WattHour,
    #[serde(rename = "kWh")]
    KilowattHour,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum ElectricalPowerUnit {
    #[serde(rename = "GW")]
    Gigawatt,
    #[serde(rename = "MVA")]
    MegavoltAmpere,
    #[serde(rename = "MW")]
    Megawatt,
    #[serde(rename = "VA")]
    VoltAmpere,
    #[serde(rename = "W")]
    Watt,
    #[serde(rename = "kVA")]
    KilovoltAmpere,
    #[serde(rename = "kW")]
    Kilowatt,
    #[serde(rename = "var")]
    VoltAmpereReactive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum IdentifierType {
    #[serde(rename = "DID")]
    Did,
    #[serde(rename = "DPP_EU")]
    DppEu,
    #[serde(rename = "DUNS")]
    Duns,
    #[serde(rename = "FEIN")]
    Fein,
    #[serde(rename = "LEI")]
    Lei,
    Other,
    #[serde(rename = "PEN")]
    Pen,
    ProdCode,
    #[serde(rename = "UEI")]
    Uei,
    #[serde(rename = "UPC")]
    Upc,
    #[serde(rename = "UUID")]
    Uuid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum LengthUnit {
    #[serde(rename = "cm")]
    Centimetre,
    #[serde(rename = "dm")]
    Decimetre,
    #[serde(rename = "ft")]
    Foot,
    #[serde(rename = "in")]
    Inch,
    #[serde(rename = "km")]
    Kilometre,
    #[serde(rename = "m")]
    Metre,
    #[serde(rename = "mi")]
    Mile,
    #[serde(rename = "mm")]
    Millimetre,
    #[serde(rename = "nmi")]
    NauticalMile,
    #[serde(rename = "yd")]
    Yard,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum MassUnit {
    #[serde(rename = "Gt")]
    Gigatonne,
    #[serde(rename = "Mt")]
    Megatonne,
    #[serde(rename = "g")]
    Gram,
    #[serde(rename = "kg")]
    Kilogram,
    #[serde(rename = "kt")]
    Kilotonne,
    #[serde(rename = "t")]
    Tonne,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum PlaneAngleUnit {
    Degree,
    #[serde(rename = "rad")]
    Radian,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum PowerUnit {
    #[serde(rename = "GW")]
    Gigawatt,
    #[serde(rename = "MVA")]
    MegavoltAmpere,
    #[serde(rename = "MW")]
    Megawatt,
    #[serde(rename = "TW")]
    Terawatt,
    #[serde(rename = "VA")]
    VoltAmpere,
    #[serde(rename = "W")]
    Watt,
    #[serde(rename = "hp")]
    Horsepower,
    #[serde(rename = "kVA")]
    KilovoltAmpere,
    #[serde(rename = "kW")]
    Kilowatt,
    #[serde(rename = "var")]
    VoltAmpereReactive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum PressureUnit {
    Bar,
    #[serde(rename = "Pa")]
    Pascal,
    #[serde(rename = "atm")]
    StandardAtmosphere,
    #[serde(rename = "psi")]
    PoundPerSquareInch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum StandardType {
    #[serde(rename = "CSIP_2018")]
    Csip2018,
    #[serde(rename = "IEC60364_4_41_2005")]
    Iec60364_4_41_2005,
    #[serde(rename = "IEC61010_1_2010")]
    Iec61010_1_2010,
    #[serde(rename = "IEC61215_2016")]
    Iec61215_2016,
    #[serde(rename = "IEC61215_2021")]
    Iec61215_2021,
    #[serde(rename = "IEC61646_2008")]
    Iec61646_2008,
    #[serde(rename = "IEC61683_1999")]
    Iec61683_1999,
    #[serde(rename = "IEC61701_2020")]
    Iec61701_2020,
    #[serde(rename = "IEC61730_2016")]
    Iec61730_2016,
    #[serde(rename = "IEC61853_1_2011")]
    Iec61853_1_2011,
    #[serde(rename = "IEC62108_2022")]
    Iec62108_2022,
    #[serde(rename = "IEC62109_1_2010")]
    Iec62109_1_2010,
    #[serde(rename = "IEC62109_2_2011")]
    Iec62109_2_2011,
    #[serde(rename = "IECTS63019_2019")]
    Iects63019_2019,
    #[serde(rename = "IEEE2030_5_2018")]
    Ieee2030_5_2018,
    #[serde(rename = "IEEE2030_5_2023")]
    Ieee2030_5_2023,
    #[serde(rename = "IEEE2800_2022")]
    Ieee2800_2022,
    #[serde(rename = "JA12_2019")]
    Ja12_2019,
    #[serde(rename = "SAEJ3068_2018")]
    Saej3068_2018,
    #[serde(rename = "SAEJ3072_2021")]
    Saej3072_2021,
    #[serde(rename = "SPEOM_2021")]
    Speom2021,
    #[serde(rename = "UL1703_2002")]
    Ul1703_2002,
    #[serde(rename = "UL1741SA_2021")]
    Ul1741sa2021,
    #[serde(rename = "UL1741SA_2021_10")]
    Ul1741sa2021_10,
    #[serde(rename = "UL1741SA_2021_11")]
    Ul1741sa2021_11,
    #[serde(rename = "UL1741SA_2021_12")]
    Ul1741sa2021_12,
    #[serde(rename = "UL1741SA_2021_13")]
    Ul1741sa2021_13,
    #[serde(rename = "UL1741SA_2021_14")]
    Ul1741sa2021_14,
    #[serde(rename = "UL1741SA_2021_15")]
    Ul1741sa2021_15,
    #[serde(rename = "UL1741SA_2021_17")]
    Ul1741sa2021_17,
    #[serde(rename = "UL1741SA_2021_18")]
    Ul1741sa2021_18,
    #[serde(rename = "UL1741SA_2021_8")]
    Ul1741sa2021_8,
    #[serde(rename = "UL1741SA_2021_9")]
    Ul1741sa2021_9,
    #[serde(rename = "UL1741SB_2021")]
    Ul1741sb2021,
    #[serde(rename = "UL1741SC_2023")]
    Ul1741sc2023,
    #[serde(rename = "UL1973_2_2018")]
    Ul1973_2_2018,
    #[serde(rename = "UL1973_3_2022")]
    Ul1973_3_2022,
    #[serde(rename = "UL61730_2017")]
    Ul61730_2017,
    #[serde(rename = "UL9540_2016")]
    Ul9540_2016,
    #[serde(rename = "UL9540_2020")]
    Ul9540_2020,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum TempCoefficientUnit {
    #[serde(rename = "A_per_Cel")]
    AmperePerCelsius,
    #[serde(rename = "V_per_Cel")]
    VoltPerCelsius,
    #[serde(rename = "W_per_Cel")]
    WattPerCelsius,
    #[serde(rename = "percent_per_Cel")]
    PercentPerCelsius,
    #[serde(rename = "pu_per_Cel")]
    PerUnitPerCelsius,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum TemperatureUnit {
    #[serde(rename = "Cel")]
    Celsius,
    #[serde(rename = "F")]
    Fahrenheit,
    #[serde(rename = "K")]
    Kelvin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum VoltageUnit {
    #[serde(rename = "GV")]
    Gigavolt,
    #[serde(rename = "MV")]
    Megavolt,
    #[serde(rename = "V")]
    Volt,
    #[serde(rename = "kV")]
    Kilovolt,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
pub enum WeightUnit {
    #[serde(rename = "T")]
    Ton,
    #[serde(rename = "g")]
    Gram,
    #[serde(rename = "kg")]
    Kilogram,
    #[serde(rename = "lb")]
    Pound,
    #[serde(rename = "oz")]
    Ounce,
    #[serde(rename = "t")]
    Tonne,
}
