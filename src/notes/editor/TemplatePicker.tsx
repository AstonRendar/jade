import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Palette } from "../../shared/ui/Palette";
import { reportingErrors } from "../../shared/ui/notificationStore";
import { notesGateway } from "../gateway/notesGateway";

type TemplatePickerProps = {
  onPick: (template: string) => void;
  onClose: () => void;
};

export function TemplatePicker({ onPick, onClose }: TemplatePickerProps) {
  const { t } = useTranslation();
  const [templates, setTemplates] = useState<string[] | null>(null);
  const [query, setQuery] = useState("");

  useEffect(() => {
    void reportingErrors(async () =>
      setTemplates(await notesGateway.listTemplates()),
    );
  }, []);

  const options = (templates ?? [])
    .filter((path) => path.toLowerCase().includes(query.toLowerCase()))
    .map((path) => ({
      id: path,
      label: path.slice(path.lastIndexOf("/") + 1).replace(/\.md$/i, ""),
      detail: path,
    }));
  return (
    <Palette
      label={t("templates.insert")}
      placeholder={
        templates?.length === 0
          ? t("templates.none")
          : t("templates.placeholder")
      }
      query={query}
      options={options}
      onQuery={setQuery}
      onPick={(option) => onPick(option.id)}
      onClose={onClose}
    />
  );
}
