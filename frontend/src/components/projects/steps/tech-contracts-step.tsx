"use client";

import { useState } from "react";
import { ChevronDown, Plus } from "lucide-react";
import { DeploymentFields } from "@/components/projects/deployment-fields";
import { EntryRow } from "@/components/projects/entry-row";
import { TagListInput } from "@/components/projects/tag-list-input";
import { Button } from "@/components/ui/button";
import type { ProjectDraftState } from "@/components/projects/draft-state";

interface TechContractsStepProps {
  draft: ProjectDraftState;
  onChange: (patch: Partial<ProjectDraftState>) => void;
  disabled: boolean;
  fieldError: (path: string) => string | undefined;
}

const optionalTools = [
  ["frameworks", "Frameworks and libraries", "Next.js, Axum"],
  ["web3Tech", "Web3 tools", "viem, IPFS"],
  ["aiAndMl", "AI and machine learning", "PyTorch, Whisper"],
  ["databasesAndInfra", "Databases and infrastructure", "PostgreSQL, Redis"],
  ["otherTools", "Other tools", "Docker, Figma"],
] as const;

export function TechContractsStep({
  draft,
  onChange,
  disabled,
  fieldError,
}: TechContractsStepProps) {
  const { techStack, deployments } = draft;
  const [expanded, setExpanded] = useState<number | null>(null);
  const [showTools, setShowTools] = useState(
    optionalTools.some(([key]) => techStack[key].length > 0),
  );
  const toolsOpen =
    showTools ||
    optionalTools.some(([key]) => !!fieldError(`techStack.${key}`));
  const addContract = () => {
    if (disabled || deployments.length >= 15) return;
    onChange({
      deployments: [
        ...deployments,
        {
          contractName: "",
          contractAddress: "",
          network: "TESTNET",
          chain: "",
          explorerUrl: "",
        },
      ],
    });
    setExpanded(deployments.length);
  };
  const tagProps = { disabled, maxLength: 50, maxItems: 10 };
  return (
    <div className="@container space-y-6">
      <header className="space-y-1">
        <h2 className="text-lg font-medium">Tech stack and contracts</h2>
        <p className="text-sm text-muted-foreground">
          Add at least one language and one chain. Press Enter or use commas to
          separate items.
        </p>
      </header>
      <div className="grid gap-5 @lg:grid-cols-2">
        <TagListInput
          {...tagProps}
          id="stack-languages"
          label="Languages"
          placeholder="Rust, TypeScript"
          values={techStack.languages}
          error={fieldError("techStack.languages")}
          onChange={(languages) =>
            onChange({ techStack: { ...techStack, languages } })
          }
        />
        <TagListInput
          {...tagProps}
          id="project-chains"
          label="Target chains"
          placeholder="Base, Ethereum"
          values={draft.chains}
          error={fieldError("chains")}
          onChange={(chains) => onChange({ chains })}
        />
      </div>
      <section className="border-t border-border">
        <button
          type="button"
          className="flex w-full items-center justify-between gap-2 pt-5 text-left text-sm font-medium hover:text-primary focus-visible:outline-ring"
          aria-expanded={toolsOpen}
          aria-controls="optional-tools"
          onClick={() => setShowTools(!toolsOpen)}
        >
          <span>
            Frameworks and tools{" "}
            <span className="font-normal text-muted-foreground">
              (optional)
            </span>
          </span>
          <ChevronDown
            aria-hidden
            strokeWidth={1.5}
            className={toolsOpen ? "size-4 rotate-180" : "size-4"}
          />
        </button>
        <div id="optional-tools" hidden={!toolsOpen}>
          <div className="grid gap-5 pt-5 @lg:grid-cols-2">
            {optionalTools.map(([key, label, placeholder]) => (
              <TagListInput
                key={key}
                {...tagProps}
                id={`stack-${key}`}
                label={label}
                placeholder={placeholder}
                maxItems={15}
                values={techStack[key]}
                error={fieldError(`techStack.${key}`)}
                onChange={(values) =>
                  onChange({ techStack: { ...techStack, [key]: values } })
                }
              />
            ))}
          </div>
        </div>
      </section>
      <section className="space-y-4 border-t border-border pt-5">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <h3 className="text-sm font-medium">
            Deployed contracts{" "}
            <span className="font-normal text-muted-foreground">
              (optional)
            </span>
          </h3>
          {!disabled && deployments.length < 15 && (
            <Button variant="outline" size="sm" onClick={addContract}>
              <Plus aria-hidden strokeWidth={1.5} />
              Add contract
            </Button>
          )}
        </div>
        {deployments.map((deployment, index) => (
          <EntryRow
            key={index}
            name={deployment.contractName.trim() || `Contract ${index + 1}`}
            expanded={expanded === index}
            toggle={() => setExpanded(expanded === index ? null : index)}
            error={fieldError(`deployments[${index}]`)}
            onRemove={
              disabled
                ? undefined
                : () => {
                    onChange({
                      deployments: deployments.filter((_, i) => i !== index),
                    });
                    if (expanded !== null && expanded >= index)
                      setExpanded(expanded === index ? null : expanded - 1);
                  }
            }
          >
            <DeploymentFields
              deployment={deployment}
              index={index}
              disabled={disabled}
              fieldError={fieldError}
              update={(patch) =>
                onChange({
                  deployments: deployments.map((item, i) =>
                    i === index ? { ...item, ...patch } : item,
                  ),
                })
              }
            />
          </EntryRow>
        ))}
      </section>
    </div>
  );
}
