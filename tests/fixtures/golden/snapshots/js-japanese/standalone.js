import { namedMessageArgs } from "./shared.js";

/** @typedef {import("./shared.js").Mode} Mode */
/** @typedef {import("./shared.js").Stamp} Stamp */
/** @typedef {import("./shared.js").Alias} Alias */
const formatDate_calendar_japanese_skeleton_Gy_eras_1 = ["Taika (645–650)", "Hakuchi (650–671)", "Hakuhō (672–686)", "Shuchō (686–701)", "Taihō (701–704)", "Keiun (704–708)", "Wadō (708–715)", "Reiki (715–717)", "Yōrō (717–724)", "Jinki (724–729)", "Tenpyō (729–749)", "Tenpyō-kampō (749–749)", "Tenpyō-shōhō (749–757)", "Tenpyō-hōji (757–765)", "Tenpyō-jingo (765–767)", "Jingo-keiun (767–770)", "Hōki (770–780)", "Ten-ō (781–782)", "Enryaku (782–806)", "Daidō (806–810)", "Kōnin (810–824)", "Tenchō (824–834)", "Jōwa (834–848)", "Kajō (848–851)", "Ninju (851–854)", "Saikō (854–857)", "Ten-an (857–859)", "Jōgan (859–877)", "Gangyō (877–885)", "Ninna (885–889)", "Kanpyō (889–898)", "Shōtai (898–901)", "Engi (901–923)", "Enchō (923–931)", "Jōhei (931–938)", "Tengyō (938–947)", "Tenryaku (947–957)", "Tentoku (957–961)", "Ōwa (961–964)", "Kōhō (964–968)", "Anna (968–970)", "Tenroku (970–973)", "Ten’en (973–976)", "Jōgen (976–978)", "Tengen (978–983)", "Eikan (983–985)", "Kanna (985–987)", "Eien (987–989)", "Eiso (989–990)", "Shōryaku (990–995)", "Chōtoku (995–999)", "Chōhō (999–1004)", "Kankō (1004–1012)", "Chōwa (1012–1017)", "Kannin (1017–1021)", "Jian (1021–1024)", "Manju (1024–1028)", "Chōgen (1028–1037)", "Chōryaku (1037–1040)", "Chōkyū (1040–1044)", "Kantoku (1044–1046)", "Eishō (1046–1053)", "Tengi (1053–1058)", "Kōhei (1058–1065)", "Jiryaku (1065–1069)", "Enkyū (1069–1074)", "Shōho (1074–1077)", "Shōryaku (1077–1081)", "Eihō (1081–1084)", "Ōtoku (1084–1087)", "Kanji (1087–1094)", "Kahō (1094–1096)", "Eichō (1096–1097)", "Jōtoku (1097–1099)", "Kōwa (1099–1104)", "Chōji (1104–1106)", "Kashō (1106–1108)", "Tennin (1108–1110)", "Ten-ei (1110–1113)", "Eikyū (1113–1118)", "Gen’ei (1118–1120)", "Hōan (1120–1124)", "Tenji (1124–1126)", "Daiji (1126–1131)", "Tenshō (1131–1132)", "Chōshō (1132–1135)", "Hōen (1135–1141)", "Eiji (1141–1142)", "Kōji (1142–1144)", "Ten’yō (1144–1145)", "Kyūan (1145–1151)", "Ninpei (1151–1154)", "Kyūju (1154–1156)", "Hōgen (1156–1159)", "Heiji (1159–1160)", "Eiryaku (1160–1161)", "Ōho (1161–1163)", "Chōkan (1163–1165)", "Eiman (1165–1166)", "Nin’an (1166–1169)", "Kaō (1169–1171)", "Shōan (1171–1175)", "Angen (1175–1177)", "Jishō (1177–1181)", "Yōwa (1181–1182)", "Juei (1182–1184)", "Genryaku (1184–1185)", "Bunji (1185–1190)", "Kenkyū (1190–1199)", "Shōji (1199–1201)", "Kennin (1201–1204)", "Genkyū (1204–1206)", "Ken’ei (1206–1207)", "Jōgen (1207–1211)", "Kenryaku (1211–1213)", "Kenpō (1213–1219)", "Jōkyū (1219–1222)", "Jōō (1222–1224)", "Gennin (1224–1225)", "Karoku (1225–1227)", "Antei (1227–1229)", "Kanki (1229–1232)", "Jōei (1232–1233)", "Tenpuku (1233–1234)", "Bunryaku (1234–1235)", "Katei (1235–1238)", "Ryakunin (1238–1239)", "En’ō (1239–1240)", "Ninji (1240–1243)", "Kangen (1243–1247)", "Hōji (1247–1249)", "Kenchō (1249–1256)", "Kōgen (1256–1257)", "Shōka (1257–1259)", "Shōgen (1259–1260)", "Bun’ō (1260–1261)", "Kōchō (1261–1264)", "Bun’ei (1264–1275)", "Kenji (1275–1278)", "Kōan (1278–1288)", "Shōō (1288–1293)", "Einin (1293–1299)", "Shōan (1299–1302)", "Kengen (1302–1303)", "Kagen (1303–1306)", "Tokuji (1306–1308)", "Enkyō (1308–1311)", "Ōchō (1311–1312)", "Shōwa (1312–1317)", "Bunpō (1317–1319)", "Genō (1319–1321)", "Genkō (1321–1324)", "Shōchū (1324–1326)", "Karyaku (1326–1329)", "Gentoku (1329–1331)", "Genkō (1331–1334)", "Kenmu (1334–1336)", "Engen (1336–1340)", "Kōkoku (1340–1346)", "Shōhei (1346–1370)", "Kentoku (1370–1372)", "Bunchū (1372–1375)", "Tenju (1375–1379)", "Kōryaku (1379–1381)", "Kōwa (1381–1384)", "Genchū (1384–1392)", "Meitoku (1384–1387)", "Kakei (1387–1389)", "Kōō (1389–1390)", "Meitoku (1390–1394)", "Ōei (1394–1428)", "Shōchō (1428–1429)", "Eikyō (1429–1441)", "Kakitsu (1441–1444)", "Bun’an (1444–1449)", "Hōtoku (1449–1452)", "Kyōtoku (1452–1455)", "Kōshō (1455–1457)", "Chōroku (1457–1460)", "Kanshō (1460–1466)", "Bunshō (1466–1467)", "Ōnin (1467–1469)", "Bunmei (1469–1487)", "Chōkyō (1487–1489)", "Entoku (1489–1492)", "Meiō (1492–1501)", "Bunki (1501–1504)", "Eishō (1504–1521)", "Taiei (1521–1528)", "Kyōroku (1528–1532)", "Tenbun (1532–1555)", "Kōji (1555–1558)", "Eiroku (1558–1570)", "Genki (1570–1573)", "Tenshō (1573–1592)", "Bunroku (1592–1596)", "Keichō (1596–1615)", "Genna (1615–1624)", "Kan’ei (1624–1644)", "Shōho (1644–1648)", "Keian (1648–1652)", "Jōō (1652–1655)", "Meireki (1655–1658)", "Manji (1658–1661)", "Kanbun (1661–1673)", "Enpō (1673–1681)", "Tenna (1681–1684)", "Jōkyō (1684–1688)", "Genroku (1688–1704)", "Hōei (1704–1711)", "Shōtoku (1711–1716)", "Kyōhō (1716–1736)", "Genbun (1736–1741)", "Kanpō (1741–1744)", "Enkyō (1744–1748)", "Kan’en (1748–1751)", "Hōreki (1751–1764)", "Meiwa (1764–1772)", "An’ei (1772–1781)", "Tenmei (1781–1789)", "Kansei (1789–1801)", "Kyōwa (1801–1804)", "Bunka (1804–1818)", "Bunsei (1818–1830)", "Tenpō (1830–1844)", "Kōka (1844–1848)", "Kaei (1848–1854)", "Ansei (1854–1860)", "Man’en (1860–1861)", "Bunkyū (1861–1864)", "Genji (1864–1865)", "Keiō (1865–1868)", "Meiji", "Taishō", "Shōwa", "Heisei", "Reiwa"];
/**
 * @param {globalThis.Date | number | string} value
 * @returns {string}
 */
function formatDate_calendar_japanese_skeleton_Gy(value) {
  const date = coerceDate(value);
  const extendedYear = date.getUTCFullYear();
  const month = date.getUTCMonth();
  const day = date.getUTCDate();
  const era = japaneseEra(extendedYear, month, day);
  const year = extendedYear - japaneseYearOffsets[era];
  return String(year) + " " + formatDate_calendar_japanese_skeleton_Gy_eras_1[era];
}

const formatDate_calendar_japanese_skeleton_GyyyyMMdd_eras_5 = ["Taika (645–650)", "Hakuchi (650–671)", "Hakuhō (672–686)", "Shuchō (686–701)", "Taihō (701–704)", "Keiun (704–708)", "Wadō (708–715)", "Reiki (715–717)", "Yōrō (717–724)", "Jinki (724–729)", "Tenpyō (729–749)", "Tenpyō-kampō (749–749)", "Tenpyō-shōhō (749–757)", "Tenpyō-hōji (757–765)", "Tenpyō-jingo (765–767)", "Jingo-keiun (767–770)", "Hōki (770–780)", "Ten-ō (781–782)", "Enryaku (782–806)", "Daidō (806–810)", "Kōnin (810–824)", "Tenchō (824–834)", "Jōwa (834–848)", "Kajō (848–851)", "Ninju (851–854)", "Saikō (854–857)", "Ten-an (857–859)", "Jōgan (859–877)", "Gangyō (877–885)", "Ninna (885–889)", "Kanpyō (889–898)", "Shōtai (898–901)", "Engi (901–923)", "Enchō (923–931)", "Jōhei (931–938)", "Tengyō (938–947)", "Tenryaku (947–957)", "Tentoku (957–961)", "Ōwa (961–964)", "Kōhō (964–968)", "Anna (968–970)", "Tenroku (970–973)", "Ten’en (973–976)", "Jōgen (976–978)", "Tengen (978–983)", "Eikan (983–985)", "Kanna (985–987)", "Eien (987–989)", "Eiso (989–990)", "Shōryaku (990–995)", "Chōtoku (995–999)", "Chōhō (999–1004)", "Kankō (1004–1012)", "Chōwa (1012–1017)", "Kannin (1017–1021)", "Jian (1021–1024)", "Manju (1024–1028)", "Chōgen (1028–1037)", "Chōryaku (1037–1040)", "Chōkyū (1040–1044)", "Kantoku (1044–1046)", "Eishō (1046–1053)", "Tengi (1053–1058)", "Kōhei (1058–1065)", "Jiryaku (1065–1069)", "Enkyū (1069–1074)", "Shōho (1074–1077)", "Shōryaku (1077–1081)", "Eihō (1081–1084)", "Ōtoku (1084–1087)", "Kanji (1087–1094)", "Kahō (1094–1096)", "Eichō (1096–1097)", "Jōtoku (1097–1099)", "Kōwa (1099–1104)", "Chōji (1104–1106)", "Kashō (1106–1108)", "Tennin (1108–1110)", "Ten-ei (1110–1113)", "Eikyū (1113–1118)", "Gen’ei (1118–1120)", "Hōan (1120–1124)", "Tenji (1124–1126)", "Daiji (1126–1131)", "Tenshō (1131–1132)", "Chōshō (1132–1135)", "Hōen (1135–1141)", "Eiji (1141–1142)", "Kōji (1142–1144)", "Ten’yō (1144–1145)", "Kyūan (1145–1151)", "Ninpei (1151–1154)", "Kyūju (1154–1156)", "Hōgen (1156–1159)", "Heiji (1159–1160)", "Eiryaku (1160–1161)", "Ōho (1161–1163)", "Chōkan (1163–1165)", "Eiman (1165–1166)", "Nin’an (1166–1169)", "Kaō (1169–1171)", "Shōan (1171–1175)", "Angen (1175–1177)", "Jishō (1177–1181)", "Yōwa (1181–1182)", "Juei (1182–1184)", "Genryaku (1184–1185)", "Bunji (1185–1190)", "Kenkyū (1190–1199)", "Shōji (1199–1201)", "Kennin (1201–1204)", "Genkyū (1204–1206)", "Ken’ei (1206–1207)", "Jōgen (1207–1211)", "Kenryaku (1211–1213)", "Kenpō (1213–1219)", "Jōkyū (1219–1222)", "Jōō (1222–1224)", "Gennin (1224–1225)", "Karoku (1225–1227)", "Antei (1227–1229)", "Kanki (1229–1232)", "Jōei (1232–1233)", "Tenpuku (1233–1234)", "Bunryaku (1234–1235)", "Katei (1235–1238)", "Ryakunin (1238–1239)", "En’ō (1239–1240)", "Ninji (1240–1243)", "Kangen (1243–1247)", "Hōji (1247–1249)", "Kenchō (1249–1256)", "Kōgen (1256–1257)", "Shōka (1257–1259)", "Shōgen (1259–1260)", "Bun’ō (1260–1261)", "Kōchō (1261–1264)", "Bun’ei (1264–1275)", "Kenji (1275–1278)", "Kōan (1278–1288)", "Shōō (1288–1293)", "Einin (1293–1299)", "Shōan (1299–1302)", "Kengen (1302–1303)", "Kagen (1303–1306)", "Tokuji (1306–1308)", "Enkyō (1308–1311)", "Ōchō (1311–1312)", "Shōwa (1312–1317)", "Bunpō (1317–1319)", "Genō (1319–1321)", "Genkō (1321–1324)", "Shōchū (1324–1326)", "Karyaku (1326–1329)", "Gentoku (1329–1331)", "Genkō (1331–1334)", "Kenmu (1334–1336)", "Engen (1336–1340)", "Kōkoku (1340–1346)", "Shōhei (1346–1370)", "Kentoku (1370–1372)", "Bunchū (1372–1375)", "Tenju (1375–1379)", "Kōryaku (1379–1381)", "Kōwa (1381–1384)", "Genchū (1384–1392)", "Meitoku (1384–1387)", "Kakei (1387–1389)", "Kōō (1389–1390)", "Meitoku (1390–1394)", "Ōei (1394–1428)", "Shōchō (1428–1429)", "Eikyō (1429–1441)", "Kakitsu (1441–1444)", "Bun’an (1444–1449)", "Hōtoku (1449–1452)", "Kyōtoku (1452–1455)", "Kōshō (1455–1457)", "Chōroku (1457–1460)", "Kanshō (1460–1466)", "Bunshō (1466–1467)", "Ōnin (1467–1469)", "Bunmei (1469–1487)", "Chōkyō (1487–1489)", "Entoku (1489–1492)", "Meiō (1492–1501)", "Bunki (1501–1504)", "Eishō (1504–1521)", "Taiei (1521–1528)", "Kyōroku (1528–1532)", "Tenbun (1532–1555)", "Kōji (1555–1558)", "Eiroku (1558–1570)", "Genki (1570–1573)", "Tenshō (1573–1592)", "Bunroku (1592–1596)", "Keichō (1596–1615)", "Genna (1615–1624)", "Kan’ei (1624–1644)", "Shōho (1644–1648)", "Keian (1648–1652)", "Jōō (1652–1655)", "Meireki (1655–1658)", "Manji (1658–1661)", "Kanbun (1661–1673)", "Enpō (1673–1681)", "Tenna (1681–1684)", "Jōkyō (1684–1688)", "Genroku (1688–1704)", "Hōei (1704–1711)", "Shōtoku (1711–1716)", "Kyōhō (1716–1736)", "Genbun (1736–1741)", "Kanpō (1741–1744)", "Enkyō (1744–1748)", "Kan’en (1748–1751)", "Hōreki (1751–1764)", "Meiwa (1764–1772)", "An’ei (1772–1781)", "Tenmei (1781–1789)", "Kansei (1789–1801)", "Kyōwa (1801–1804)", "Bunka (1804–1818)", "Bunsei (1818–1830)", "Tenpō (1830–1844)", "Kōka (1844–1848)", "Kaei (1848–1854)", "Ansei (1854–1860)", "Man’en (1860–1861)", "Bunkyū (1861–1864)", "Genji (1864–1865)", "Keiō (1865–1868)", "M", "T", "S", "H", "R"];
/**
 * @param {globalThis.Date | number | string} value
 * @returns {string}
 */
function formatDate_calendar_japanese_skeleton_GyyyyMMdd(value) {
  const date = coerceDate(value);
  const extendedYear = date.getUTCFullYear();
  const month = date.getUTCMonth();
  const day = date.getUTCDate();
  const era = japaneseEra(extendedYear, month, day);
  const year = extendedYear - japaneseYearOffsets[era];
  const yearMagnitude = Math.abs(year);
  const yearSign = year < 0 ? "-" : "";
  return padNumber(month + 1, 2) + "/" + padNumber(day, 2) + "/" + (yearSign + padNumber(yearMagnitude, 4)) + " " + formatDate_calendar_japanese_skeleton_GyyyyMMdd_eras_5[era];
}

const formatDate_calendar_japanese_style_full_months_4 = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
const formatDate_calendar_japanese_style_full_weekdays_4 = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
/**
 * @param {globalThis.Date | number | string} value
 * @returns {string}
 */
function formatDate_calendar_japanese_style_full(value) {
  const date = coerceDate(value);
  const extendedYear = date.getUTCFullYear();
  const month = date.getUTCMonth();
  const day = date.getUTCDate();
  const era = japaneseEra(extendedYear, month, day);
  const year = extendedYear - japaneseYearOffsets[era];
  return formatDate_calendar_japanese_style_full_weekdays_4[date.getUTCDay()] + ", " + formatDate_calendar_japanese_style_full_months_4[month] + " " + String(day) + ", " + String(year) + " " + formatDate_calendar_japanese_skeleton_Gy_eras_1[era];
}

/**
 * @param {number} value
 * @param {number} length
 * @returns {string}
 */
function padNumber(value, length) {
  return String(value).padStart(length, "0");
}

/**
 * @param {globalThis.Date | number | string} value
 * @returns {globalThis.Date}
 */
function coerceDate(value) {
  /** @type {globalThis.Date} */
  let date;
  if (value instanceof Date) {
    date = value;
  } else if (typeof value === "string") {
    const fields = /^(?!-000000)(\d{4}|[+-]\d{6})-(\d{2})-(\d{2})(?:T\d{2}:\d{2}(?::\d{2}(?:\.\d+)?)?(Z|[+-]\d{2}:\d{2})?)?$/.exec(value);
    if (!fields) throwInvalidDate();
    const year = Number(fields[1]);
    const month = Number(fields[2]);
    const day = Number(fields[3]);
    validateDateFields(year, month, day);
    if (value.length === fields[1].length + 6) {
      date = new Date(0);
      date.setUTCFullYear(year, month - 1, day);
    } else {
      date = new Date(fields[4] ? value : `${value}Z`);
    }
  } else {
    date = new Date(value);
  }
  if (!Number.isFinite(date.getTime())) {
    throwInvalidDate();
  }
  return date;
}

/**
 * @param {number} year
 * @param {number} month
 * @param {number} day
 * @returns {void}
 */
function validateDateFields(year, month, day) {
  const days = month === 2
    ? (year % 4 === 0 && (year % 100 !== 0 || year % 400 === 0) ? 29 : 28)
    : (month === 4 || month === 6 || month === 9 || month === 11 ? 30 : 31);
  if (
    month < 1 || month > 12 || day < 1 || day > days
  ) {
    throwInvalidDate();
  }
}

/** @returns {never} */
function throwInvalidDate() {
  throw new RangeError("Linguini: invalid date value");
}

const japaneseYearOffsets = [644, 649, 671, 685, 700, 703, 707, 714, 716, 723, 728, 748, 748, 756, 764, 766, 769, 780, 781, 805, 809, 823, 833, 847, 850, 853, 856, 858, 876, 884, 888, 897, 900, 922, 930, 937, 946, 956, 960, 963, 967, 969, 972, 975, 977, 982, 984, 986, 988, 989, 994, 998, 1003, 1011, 1016, 1020, 1023, 1027, 1036, 1039, 1043, 1045, 1052, 1057, 1064, 1068, 1073, 1076, 1080, 1083, 1086, 1093, 1095, 1096, 1098, 1103, 1105, 1107, 1109, 1112, 1117, 1119, 1123, 1125, 1130, 1131, 1134, 1140, 1141, 1143, 1144, 1150, 1153, 1155, 1158, 1159, 1160, 1162, 1164, 1165, 1168, 1170, 1174, 1176, 1180, 1181, 1183, 1184, 1189, 1198, 1200, 1203, 1205, 1206, 1210, 1212, 1218, 1221, 1223, 1224, 1226, 1228, 1231, 1232, 1233, 1234, 1237, 1238, 1239, 1242, 1246, 1248, 1255, 1256, 1258, 1259, 1260, 1263, 1274, 1277, 1287, 1292, 1298, 1301, 1302, 1305, 1307, 1310, 1311, 1316, 1318, 1320, 1323, 1325, 1328, 1330, 1333, 1335, 1339, 1345, 1369, 1371, 1374, 1378, 1380, 1383, 1386, 1386, 1388, 1389, 1393, 1427, 1428, 1440, 1443, 1448, 1451, 1454, 1456, 1459, 1465, 1466, 1468, 1486, 1488, 1491, 1500, 1503, 1520, 1527, 1531, 1554, 1557, 1569, 1572, 1591, 1595, 1614, 1623, 1643, 1647, 1651, 1654, 1657, 1660, 1672, 1680, 1683, 1687, 1703, 1710, 1715, 1735, 1740, 1743, 1747, 1750, 1763, 1771, 1780, 1788, 1800, 1803, 1817, 1829, 1843, 1847, 1853, 1859, 1860, 1863, 1864, 1867, 1911, 1925, 1988, 2018];
/**
 * @param {number} year
 * @param {number} month
 * @param {number} day
 * @returns {number}
 */
function japaneseEra(year, month, day) {
  const calendarDay = year * 512 + month * 32 + day;
  if (calendarDay < 627028) {
    if (calendarDay < 532810) {
      if (calendarDay < 453173) {
        if (calendarDay < 391687) {
          if (calendarDay < 366338) {
            if (calendarDay < 351444) {
              if (calendarDay < 332847) {
                return 0;
              }
              if (calendarDay < 344065) {
                return 1;
              }
              return 2;
            }
            if (calendarDay < 360586) {
              if (calendarDay < 358997) {
                return 3;
              }
              return 4;
            }
            if (calendarDay < 362507) {
              return 5;
            }
            return 6;
          }
          if (calendarDay < 373477) {
            if (calendarDay < 367441) {
              return 7;
            }
            if (calendarDay < 370724) {
              return 8;
            }
            return 9;
          }
          if (calendarDay < 383682) {
            if (calendarDay < 383598) {
              return 10;
            }
            return 11;
          }
          if (calendarDay < 387826) {
            return 12;
          }
          return 13;
        }
        if (calendarDay < 421893) {
          if (calendarDay < 399873) {
            if (calendarDay < 392944) {
              return 14;
            }
            if (calendarDay < 394529) {
              return 15;
            }
            return 16;
          }
          if (calendarDay < 412818) {
            if (calendarDay < 400627) {
              return 17;
            }
            return 18;
          }
          if (calendarDay < 414995) {
            return 19;
          }
          return 20;
        }
        if (calendarDay < 437598) {
          if (calendarDay < 434349) {
            if (calendarDay < 427011) {
              return 21;
            }
            return 22;
          }
          if (calendarDay < 435836) {
            return 23;
          }
          return 24;
        }
        if (calendarDay < 439919) {
          if (calendarDay < 438837) {
            return 25;
          }
          return 26;
        }
        if (calendarDay < 449136) {
          return 27;
        }
        return 28;
      }
      if (calendarDay < 501085) {
        if (calendarDay < 484982) {
          if (calendarDay < 461519) {
            if (calendarDay < 455291) {
              return 29;
            }
            if (calendarDay < 459898) {
              return 30;
            }
            return 31;
          }
          if (calendarDay < 476794) {
            if (calendarDay < 472683) {
              return 32;
            }
            return 33;
          }
          if (calendarDay < 480406) {
            return 34;
          }
          return 35;
        }
        if (calendarDay < 495853) {
          if (calendarDay < 492080) {
            if (calendarDay < 490299) {
              return 36;
            }
            return 37;
          }
          if (calendarDay < 493770) {
            return 38;
          }
          return 39;
        }
        if (calendarDay < 498548) {
          if (calendarDay < 496729) {
            return 40;
          }
          return 41;
        }
        if (calendarDay < 499917) {
          return 42;
        }
        return 43;
      }
      if (calendarDay < 511501) {
        if (calendarDay < 505445) {
          if (calendarDay < 503407) {
            return 44;
          }
          if (calendarDay < 504443) {
            return 45;
          }
          return 46;
        }
        if (calendarDay < 507207) {
          if (calendarDay < 506600) {
            return 47;
          }
          return 48;
        }
        if (calendarDay < 509494) {
          return 49;
        }
        return 50;
      }
      if (calendarDay < 522786) {
        if (calendarDay < 518521) {
          if (calendarDay < 514260) {
            return 51;
          }
          return 52;
        }
        if (calendarDay < 520823) {
          return 53;
        }
        return 54;
      }
      if (calendarDay < 526553) {
        if (calendarDay < 524493) {
          return 55;
        }
        return 56;
      }
      if (calendarDay < 531061) {
        return 57;
      }
      return 58;
    }
    if (calendarDay < 584828) {
      if (calendarDay < 562005) {
        if (calendarDay < 550135) {
          if (calendarDay < 539147) {
            if (calendarDay < 534872) {
              return 59;
            }
            if (calendarDay < 535662) {
              return 60;
            }
            return 61;
          }
          if (calendarDay < 545506) {
            if (calendarDay < 541949) {
              return 62;
            }
            return 63;
          }
          if (calendarDay < 547437) {
            return 64;
          }
          return 65;
        }
        if (calendarDay < 555047) {
          if (calendarDay < 551761) {
            return 66;
          }
          if (calendarDay < 553514) {
            return 67;
          }
          return 68;
        }
        if (calendarDay < 560495) {
          if (calendarDay < 556647) {
            return 69;
          }
          return 70;
        }
        if (calendarDay < 561521) {
          return 71;
        }
        return 72;
      }
      if (calendarDay < 572515) {
        if (calendarDay < 566377) {
          if (calendarDay < 562940) {
            return 73;
          }
          if (calendarDay < 565290) {
            return 74;
          }
          return 75;
        }
        if (calendarDay < 568525) {
          if (calendarDay < 567523) {
            return 76;
          }
          return 77;
        }
        if (calendarDay < 570061) {
          return 78;
        }
        return 79;
      }
      if (calendarDay < 579101) {
        if (calendarDay < 575587) {
          if (calendarDay < 573546) {
            return 80;
          }
          return 81;
        }
        if (calendarDay < 576534) {
          return 82;
        }
        return 83;
      }
      if (calendarDay < 581243) {
        if (calendarDay < 579819) {
          return 84;
        }
        return 85;
      }
      if (calendarDay < 584394) {
        return 86;
      }
      return 87;
    }
    if (calendarDay < 602852) {
      if (calendarDay < 593930) {
        if (calendarDay < 589338) {
          if (calendarDay < 585783) {
            return 88;
          }
          if (calendarDay < 586454) {
            return 89;
          }
          return 90;
        }
        if (calendarDay < 591995) {
          if (calendarDay < 591164) {
            return 91;
          }
          return 92;
        }
        if (calendarDay < 593524) {
          return 93;
        }
        return 94;
      }
      if (calendarDay < 597243) {
        if (calendarDay < 595549) {
          if (calendarDay < 594692) {
            return 95;
          }
          return 96;
        }
        if (calendarDay < 596645) {
          return 97;
        }
        return 98;
      }
      if (calendarDay < 599669) {
        if (calendarDay < 598632) {
          return 99;
        }
        return 100;
      }
      if (calendarDay < 601820) {
        return 101;
      }
      return 102;
    }
    if (calendarDay < 614957) {
      if (calendarDay < 606320) {
        if (calendarDay < 604878) {
          return 103;
        }
        if (calendarDay < 605339) {
          return 104;
        }
        return 105;
      }
      if (calendarDay < 609387) {
        if (calendarDay < 606958) {
          return 106;
        }
        return 107;
      }
      if (calendarDay < 614011) {
        return 108;
      }
      return 109;
    }
    if (calendarDay < 620105) {
      if (calendarDay < 617595) {
        if (calendarDay < 616500) {
          return 110;
        }
        return 111;
      }
      if (calendarDay < 618297) {
        return 112;
      }
      return 113;
    }
    if (calendarDay < 624236) {
      if (calendarDay < 621414) {
        return 114;
      }
      return 115;
    }
    if (calendarDay < 625773) {
      return 116;
    }
    return 117;
  }
  if (calendarDay < 745177) {
    if (calendarDay < 671356) {
      if (calendarDay < 643365) {
        if (calendarDay < 632595) {
          if (calendarDay < 629317) {
            if (calendarDay < 627316) {
              return 118;
            }
            if (calendarDay < 628586) {
              return 119;
            }
            return 120;
          }
          if (calendarDay < 631407) {
            if (calendarDay < 630882) {
              return 121;
            }
            return 122;
          }
          if (calendarDay < 632133) {
            return 123;
          }
          return 124;
        }
        if (calendarDay < 635088) {
          if (calendarDay < 634199) {
            return 125;
          }
          if (calendarDay < 634407) {
            return 126;
          }
          return 127;
        }
        if (calendarDay < 638524) {
          if (calendarDay < 636474) {
            return 128;
          }
          return 129;
        }
        if (calendarDay < 639570) {
          return 130;
        }
        return 131;
      }
      if (calendarDay < 654397) {
        if (calendarDay < 645229) {
          if (calendarDay < 643662) {
            return 132;
          }
          if (calendarDay < 644698) {
            return 133;
          }
          return 134;
        }
        if (calendarDay < 647228) {
          if (calendarDay < 645684) {
            return 135;
          }
          return 136;
        }
        if (calendarDay < 652921) {
          return 137;
        }
        return 138;
      }
      if (calendarDay < 666965) {
        if (calendarDay < 662245) {
          if (calendarDay < 659580) {
            return 139;
          }
          return 140;
        }
        if (calendarDay < 665209) {
          return 141;
        }
        return 142;
      }
      if (calendarDay < 669038) {
        if (calendarDay < 667365) {
          return 143;
        }
        return 144;
      }
      if (calendarDay < 669993) {
        return 145;
      }
      return 146;
    }
    if (calendarDay < 704155) {
      if (calendarDay < 680701) {
        if (calendarDay < 675452) {
          if (calendarDay < 671828) {
            return 147;
          }
          if (calendarDay < 674339) {
            return 148;
          }
          return 149;
        }
        if (calendarDay < 678249) {
          if (calendarDay < 676407) {
            return 150;
          }
          return 151;
        }
        if (calendarDay < 679034) {
          return 152;
        }
        return 153;
      }
      if (calendarDay < 686204) {
        if (calendarDay < 683037) {
          if (calendarDay < 681705) {
            return 154;
          }
          return 155;
        }
        if (calendarDay < 684093) {
          return 156;
        }
        return 157;
      }
      if (calendarDay < 701656) {
        if (calendarDay < 689512) {
          return 158;
        }
        return 159;
      }
      if (calendarDay < 702561) {
        return 160;
      }
      return 161;
    }
    if (calendarDay < 711770) {
      if (calendarDay < 708732) {
        if (calendarDay < 706134) {
          return 162;
        }
        if (calendarDay < 707114) {
          return 163;
        }
        return 164;
      }
      if (calendarDay < 710391) {
        if (calendarDay < 710390) {
          return 165;
        }
        return 166;
      }
      if (calendarDay < 711209) {
        return 167;
      }
      return 168;
    }
    if (calendarDay < 737841) {
      if (calendarDay < 731259) {
        if (calendarDay < 713925) {
          return 169;
        }
        return 170;
      }
      if (calendarDay < 731909) {
        return 171;
      }
      return 172;
    }
    if (calendarDay < 742108) {
      if (calendarDay < 739365) {
        return 173;
      }
      return 174;
    }
    if (calendarDay < 743641) {
      return 175;
    }
    return 176;
  }
  if (calendarDay < 862261) {
    if (calendarDay < 797756) {
      if (calendarDay < 762613) {
        if (calendarDay < 750652) {
          if (calendarDay < 746268) {
            return 177;
          }
          if (calendarDay < 747893) {
            return 178;
          }
          return 179;
        }
        if (calendarDay < 752252) {
          if (calendarDay < 751171) {
            return 180;
          }
          return 181;
        }
        if (calendarDay < 761565) {
          return 182;
        }
        return 183;
      }
      if (calendarDay < 778999) {
        if (calendarDay < 768573) {
          if (calendarDay < 764115) {
            return 184;
          }
          return 185;
        }
        if (calendarDay < 770110) {
          return 186;
        }
        return 187;
      }
      if (calendarDay < 784605) {
        if (calendarDay < 782580) {
          return 188;
        }
        return 189;
      }
      if (calendarDay < 796471) {
        return 190;
      }
      return 191;
    }
    if (calendarDay < 842096) {
      if (calendarDay < 815464) {
        if (calendarDay < 803959) {
          return 192;
        }
        if (calendarDay < 805596) {
          return 193;
        }
        return 194;
      }
      if (calendarDay < 827085) {
        if (calendarDay < 817467) {
          return 195;
        }
        return 196;
      }
      if (calendarDay < 831550) {
        return 197;
      }
      return 198;
    }
    if (calendarDay < 849111) {
      if (calendarDay < 846098) {
        if (calendarDay < 843823) {
          return 199;
        }
        return 200;
      }
      if (calendarDay < 847469) {
        return 201;
      }
      return 202;
    }
    if (calendarDay < 856853) {
      if (calendarDay < 850553) {
        return 203;
      }
      return 204;
    }
    if (calendarDay < 860957) {
      return 205;
    }
    return 206;
  }
  if (calendarDay < 923691) {
    if (calendarDay < 892981) {
      if (calendarDay < 876153) {
        if (calendarDay < 864542) {
          return 207;
        }
        if (calendarDay < 872525) {
          return 208;
        }
        return 209;
      }
      if (calendarDay < 888956) {
        if (calendarDay < 878774) {
          return 210;
        }
        return 211;
      }
      if (calendarDay < 891451) {
        return 212;
      }
      return 213;
    }
    if (calendarDay < 907600) {
      if (calendarDay < 896827) {
        if (calendarDay < 895180) {
          return 214;
        }
        return 215;
      }
      if (calendarDay < 903330) {
        return 216;
      }
      return 217;
    }
    if (calendarDay < 915993) {
      if (calendarDay < 911970) {
        return 218;
      }
      return 219;
    }
    if (calendarDay < 922149) {
      return 220;
    }
    return 221;
  }
  if (calendarDay < 952883) {
    if (calendarDay < 944482) {
      if (calendarDay < 930934) {
        return 222;
      }
      if (calendarDay < 937322) {
        return 223;
      }
      return 224;
    }
    if (calendarDay < 949595) {
      if (calendarDay < 946236) {
        return 225;
      }
      return 226;
    }
    if (calendarDay < 952402) {
      return 227;
    }
    return 228;
  }
  if (calendarDay < 979166) {
    if (calendarDay < 954983) {
      if (calendarDay < 954420) {
        return 229;
      }
      return 230;
    }
    if (calendarDay < 956727) {
      return 231;
    }
    return 232;
  }
  if (calendarDay < 1018376) {
    if (calendarDay < 986489) {
      return 233;
    }
    return 234;
  }
  if (calendarDay < 1033857) {
    return 235;
  }
  return 236;
}
const __lgl_form_Mode = {
  receipt: {
    label: /** @type {(value: globalThis.Date | number | string) => string} */ ((value) => {
      String(value);
      return formatDate_calendar_japanese_style_full(value);
    }),
  },
};
/**
 * @param {string} value
 * @returns {string}
 */
function Echo(value) {
  return String(value);
}
const __lgl_keys_root = ["primary", "value", "mode"];
/**
 * @overload
 * @param {Alias} primary
 * @param {globalThis.Date | number | string} value
 * @param {Mode} mode
 * @returns {string}
 */
/**
 * @overload
 * @param {{ primary: Alias; value: globalThis.Date | number | string; mode: Mode }} args
 * @returns {string}
 */
/** @returns {string} */
export function message() {
  const __lgl_named_args = namedMessageArgs(arguments.length, arguments[0], __lgl_keys_root);
  const primary = /** @type {Alias} */ (__lgl_named_args ? __lgl_named_args.primary : arguments[0]);
  const value = /** @type {globalThis.Date | number | string} */ (__lgl_named_args ? __lgl_named_args.value : arguments[1]);
  const mode = /** @type {Mode} */ (__lgl_named_args ? __lgl_named_args.mode : arguments[2]);
  return formatDate_calendar_japanese_skeleton_Gy(primary) + "|" + Echo(formatDate_calendar_japanese_skeleton_GyyyyMMdd(value)) + "|" + __lgl_form_Mode[mode].label(value);
}
//# sourceMappingURL=standalone.js.map
