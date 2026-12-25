package app.wattlark.attendant.ui.theme

/** The set that the app packages, read from the website's own files. */
val websitePictures = PictureSet(readPictures("items.json"), readPictures("colours.json"))

fun readPictures(name: String) = checkNotNull(PictureSet::class.java.classLoader?.getResource(name)) { "no $name" }.readText()
