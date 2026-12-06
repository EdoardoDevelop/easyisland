// Permessi per livelli (src-tauri/src/permits.rs, docs/chat.md): the reversible
// tools in the user's words, for the card's «Consenti sempre», Impostazioni →
// Chat and what a task may do by itself. Which tools are reversible is decided
// in Rust (hook/src/tool_list.rs `REVERSIBLE`); this only names them.

import { t } from "./i18n";

const NAMES: Record<string, string> = {
  notion_add_row: t("Aggiungere righe a Notion"),
  notion_update_row: t("Cambiare righe di Notion"),
  todo_add: t("Aggiungere attività a To Do"),
  todo_update: t("Cambiare attività di To Do"),
  add_to_tray: t("Mettere file nel Vassoio"),
  move_to_work_folder: t("Spostare file dal Vassoio alla cartella di lavoro"),
};

/** The other tools that change something, for «Cosa ho fatto»: always asked. */
const OTHERS: Record<string, string> = {
  run_quick_action: t("Eseguire un'azione rapida"),
  quick_action_create: t("Creare un'azione rapida"),
  quick_action_update: t("Cambiare un'azione rapida"),
  quick_action_delete: t("Eliminare un'azione rapida"),
  open_app: t("Aprire un programma"),
  open_url: t("Aprire un link"),
  rdm_open: t("Aprire una connessione in RDM"),
  dvc_new_credential: t("Creare una credenziale in Devolutions Cloud"),
  dvc_new_password_list: t("Creare una lista password in Devolutions Cloud"),
  dvc_new_entry: t("Creare una voce in Devolutions Cloud"),
  write_clipboard: t("Scrivere negli appunti"),
  notion_delete_row: t("Eliminare righe di Notion"),
  remote_run: t("Eseguire un comando sul PC remoto"),
  create_automation: t("Creare un'automazione"),
  set_automation_enabled: t("Accendere o spegnere un'automazione"),
  set_setting: t("Cambiare un'impostazione"),
  skill_save: t("Salvare un'abilità"),
  document_create: t("Creare un documento Word"),
  sheet_create: t("Creare un foglio Excel"),
  sheet_edit: t("Aggiornare un foglio Excel"),
  document_pdf: t("Trasformare un documento in PDF"),
  pdf_merge: t("Unire dei PDF"),
  pdf_split: t("Dividere un PDF"),
  document_template_add: t("Aggiungere un modello di documento"),
  island_layout_set: t("Cambiare pulsanti e schede dell'isola"),
  island_layout_undo: t("Annullare una modifica all'isola"),
  custom_create: t("Creare un'integrazione personale"),
  custom_update: t("Cambiare un'integrazione personale"),
  custom_call: t("Usare un'integrazione personale"),
  custom_add_record: t("Aggiungere una scheda a un'integrazione personale"),
  task_create: t("Creare un compito"),
};

/** A tool of EasyIsland in words; unknown ones keep their name. */
export function toolWords(tool: string): string {
  return NAMES[tool] ?? OTHERS[tool] ?? tool;
}

/** The reversible tools, in the order they are offered. */
export const REVERSIBLE_TOOLS = Object.keys(NAMES);

export const isReversible = (tool: string) => tool in NAMES;
