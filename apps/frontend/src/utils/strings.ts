export function formatPatch(version?: string) {
    if (!version) return "";
    const match = /^(\d+)\.(\d+)(?:\.\d+)?$/.exec(version);
    if (!match) return version;
    const major = Number(match[1]);
    // Data Dragon 15.x and 16.x correspond to public seasons 25 and 26.
    return `${major >= 15 && major < 25 ? major + 10 : major}.${match[2]}`;
}

export const capitalize = (str: string) =>
    str.charAt(0).toUpperCase() + str.slice(1);

export const overflowEllipsis = (str: string, length: number) =>
    str.length > length + 1 ? str.slice(0, length) + "..." : str;
