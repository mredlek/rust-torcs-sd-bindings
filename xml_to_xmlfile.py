#!/usr/bin/env python3
import re;
import sys
from xml.dom import minidom

def main():
    try:
        doc = minidom.parse(sys.stdin)
    except Exception as exc:
        print(f"Could not parse XML: {exc}", file=sys.stderr)
        sys.exit(1)

    if len(sys.argv) != 2:
        print(f"Usage: {sys.argv[0]} ARG", file=sys.stderr)
        sys.exit(2)

    rustname = sys.argv[1]
    
    root = doc.documentElement
    sys.stdout.write(f"xmlfile!(root({rustname} ")
    handle_section("\t", root, rustname)
    sys.stdout.write(f"))\n");

def handle_section(indent: str, section, rustname: str):
    sys.stdout.write(f"{{");
    start = ""
    for node in section.childNodes:
        if node.nodeType == node.ELEMENT_NODE:
            if node.tagName == "attstr":
                name = node.getAttribute("name")
                function_rustname = to_lower_snake_case(name);
                sys.stdout.write(f"{start}\n{indent}\t{function_rustname}: string(c\"{name}\")");
                start = ","
            elif node.tagName == "attnum":
                name = node.getAttribute("name")
                function_rustname = to_lower_snake_case(name);
                unit = None
                if node.hasAttribute("unit"):
                    unit = node.getAttribute("unit");
                match unit:
                    case None:
                        sys.stdout.write(f"{start}\n{indent}\t{function_rustname}: number(c\"{name}\")");
                    case "m" | "km" | "mm" | "in":
                        sys.stdout.write(f"{start}\n{indent}\t{function_rustname}: number(uom::si::f32::Length, c\"{name}\")");
                    case "mph" | "km/h":
                        sys.stdout.write(f"{start}\n{indent}\t{function_rustname}: number(uom::si::f32::Velocity, c\"{name}\")");
                    case "s":
                        sys.stdout.write(f"{start}\n{indent}\t{function_rustname}: number(uom::si::f32::Time, c\"{name}\")");
                    case "Pa" | "kPa":
                        sys.stdout.write(f"{start}\n{indent}\t{function_rustname}: number(uom::si::f32::Pressure, c\"{name}\")");
                    case "cm2" | "m2" | "mm2":
                        sys.stdout.write(f"{start}\n{indent}\t{function_rustname}: number(uom::si::f32::Area, c\"{name}\")");
                    case "lbs/in" | "N/m":
                        sys.stdout.write(f"{start}\n{indent}\t{function_rustname}: number(crate::algtools::SpringRate, c\"{name}\")");
                    case "lbs/in/s" | "N/m/s":
                        sys.stdout.write(f"{start}\n{indent}\t{function_rustname}: number(crate::algtools::SpringRatePerTime, c\"{name}\")");
                    case "l":
                        sys.stdout.write(f"{start}\n{indent}\t{function_rustname}: number(uom::si::f32::Volume, c\"{name}\")");
                    case "kg":
                        sys.stdout.write(f"{start}\n{indent}\t{function_rustname}: number(uom::si::f32::Mass, c\"{name}\")");
                    case "deg" | "rad":
                        sys.stdout.write(f"{start}\n{indent}\t{function_rustname}: number(uom::si::f32::Angle, c\"{name}\")");
                    case "%":
                        sys.stdout.write(f"{start}\n{indent}\t{function_rustname}: number(uom::si::f32::Ratio, c\"{name}\")");
                    case "kg.m2":
                        sys.stdout.write(f"{start}\n{indent}\t{function_rustname}: number(uom::si::f32::MomentOfInertia, c\"{name}\")");
                    case "N.m":
                        sys.stdout.write(f"{start}\n{indent}\t{function_rustname}: number(uom::si::f32::Torque, c\"{name}\")");
                    case "rpm" | "rad/s" | "deg/s":
                        sys.stdout.write(f"{start}\n{indent}\t{function_rustname}: number(uom::si::f32::AngularVelocity, c\"{name}\")");
                    case _:
                        sys.stdout.write(f"{start}\n{indent}\t{function_rustname}: number(/* uom::si::f32:: {unit}, */c\"{name}\")");
                start = ","


            elif node.tagName == "section":
                name = node.getAttribute("name");
                section_rustname = rustname + to_upper_camel_case(name);
                function_rustname = to_lower_snake_case(name);
                sys.stdout.write(f"\n{start}{indent}\t{function_rustname}: section({section_rustname}, \"{name}\", ");
                handle_section(f"{indent}\t", node, section_rustname);
                sys.stdout.write(f")")
                start = ","
    sys.stdout.write(f"\n{indent}}}");
                


def to_upper_camel_case(text: str) -> str:
    words = re.findall(r"[A-Za-z0-9]+", text)
    result = "".join(word[0].upper() + word[1:] for word in words)

    if not result:
        raise ValueError("String contains no letters or digits")
    if result[0].isdigit():
        result = "_" + result

    return result


def to_lower_snake_case(text: str) -> str:
    # Split acronym-to-word boundaries, e.g. "XMLParser" -> "XML_Parser"
    text = re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1_\2", text)
    # Split lowercase/digit-to-uppercase boundaries, e.g. "frontWing" -> "front_Wing"
    text = re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", text)

    result = "_".join(re.findall(r"[A-Za-z0-9]+", text)).lower()

    if not result:
        raise ValueError("String contains no letters or digits")
    if result[0].isdigit():
        result = "_" + result

    return result


main()
