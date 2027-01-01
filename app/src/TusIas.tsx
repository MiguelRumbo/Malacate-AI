import type { ComponentProps } from "react";
import { useResumen } from "./modulos/consumo/Resumen";
import { Motores } from "./modulos/motores/Motores";

type Props = Omit<ComponentProps<typeof Motores>, "porDia" | "enQue"> & Parameters<typeof useResumen>[0];

/** Lo que le queda a cada IA y lo que se ha usado, en una pantalla. */
export function TusIas({ puente, nombreHilo, alVerTodo, ...resto }: Props) {
  const resumen = useResumen({ puente, nombreHilo, alVerTodo });
  return <Motores {...resto} {...resumen} />;
}
