// German or English. Both versions of a text stand next to each other where it is used.

export type Language = "de" | "en";

class Lang {
  current = $state<Language>("de");
}

export const lang = new Lang();

/** Read it in markup or in `$derived`, so the text changes with the language. */
export const t = (german: string, english: string) => (lang.current === "de" ? german : english);
