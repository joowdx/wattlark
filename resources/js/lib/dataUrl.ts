/** The `data:` address of a picture: the content policy has no `blob:`. */
export const dataUrl = (picture: Blob) =>
    new Promise<string>((resolve, reject) => {
        const reader = new FileReader();
        reader.onload = () => resolve(reader.result as string);
        reader.onerror = () => reject(new Error('The picture is not readable'));
        reader.readAsDataURL(picture);
    });
