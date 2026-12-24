import { Component, type ReactNode } from "react";
import { textos } from "../../textos/es";
import { Boton } from "../../ui/Boton";

/** Si algo de la conversación no se puede dibujar, la ventana no queda en blanco. */
export class Resguardo extends Component<{ children: ReactNode }, { fallo: boolean }> {
  state = { fallo: false };

  static getDerivedStateFromError() {
    return { fallo: true };
  }

  render() {
    if (!this.state.fallo) return this.props.children;
    return (
      <div className="hilo-fallo" role="alert">
        <p>{textos.fallo.pantalla}</p>
        <Boton onClick={() => this.setState({ fallo: false })}>{textos.fallo.reintentar}</Boton>
      </div>
    );
  }
}
