import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { SimpleSelect } from "@/components/ui/simple-select";
import type { DeploymentDto, DeploymentNetwork } from "@/types/api/projects";

const networks: { value: DeploymentNetwork; label: string }[] = [
  { value: "MAINNET", label: "Mainnet" },
  { value: "TESTNET", label: "Testnet" },
  { value: "LOCALNET", label: "Localnet" },
];

export function DeploymentFields({
  deployment,
  index,
  update,
  disabled,
  fieldError,
}: {
  deployment: DeploymentDto;
  index: number;
  update: (patch: Partial<DeploymentDto>) => void;
  disabled: boolean;
  fieldError: (path: string) => string | undefined;
}) {
  const field = (
    key: Exclude<keyof DeploymentDto, "network">,
    label: string,
    placeholder: string,
    maxLength: number,
  ) => {
    const id = `deployment-${index}-${key}`;
    const error = fieldError(`deployments[${index}].${key}`);
    return (
      <div className="min-w-0 space-y-2">
        <Label htmlFor={id}>{label}</Label>
        <Input
          id={id}
          type={key === "explorerUrl" ? "url" : "text"}
          value={deployment[key] ?? ""}
          maxLength={maxLength}
          disabled={disabled}
          className={
            key === "contractAddress" ? "font-mono tabular-nums" : undefined
          }
          placeholder={placeholder}
          aria-invalid={!!error}
          onChange={(e) => update({ [key]: e.target.value })}
        />
        {error && (
          <p role="alert" className="text-xs text-destructive">
            {error}
          </p>
        )}
      </div>
    );
  };
  return (
    <>
      {field("contractName", "Contract name", "VaultEscrow", 80)}
      <div className="grid gap-4 @md:grid-cols-2">
        {field("chain", "Chain", "Base", 60)}
        <div className="space-y-2">
          <Label htmlFor={`network-${index}`}>Network</Label>
          <SimpleSelect
            id={`network-${index}`}
            ariaLabel="Network"
            disabled={disabled}
            className="w-full"
            options={networks}
            value={deployment.network}
            onValueChange={(value) => {
              const network = networks.find((item) => item.value === value);
              if (network) update({ network: network.value });
            }}
          />
        </div>
      </div>
      {field("contractAddress", "Contract address or program ID", "0x…", 128)}
      {field(
        "explorerUrl",
        "Explorer link (optional)",
        "https://basescan.org/address/…",
        2048,
      )}
    </>
  );
}
