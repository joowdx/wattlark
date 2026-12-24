package app.wattlark.attendant.ui.theme

/** The set that the app packages, read from the website's own files. */
val websitePictures = PictureSet(read("items.json"), read("colours.json"))

private fun read(name: String) = checkNotNull(PictureSet::class.java.classLoader?.getResource(name)) { "no $name" }.readText()
